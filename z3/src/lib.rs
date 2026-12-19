use std::collections::BTreeSet;
use std::ffi::{CStr, CString};
use std::marker::PhantomData;
use z3_sys::{
    ErrorCode, Z3_L_FALSE, Z3_L_TRUE, Z3_ast, Z3_ast_vector, Z3_ast_vector_dec_ref,
    Z3_ast_vector_get, Z3_ast_vector_inc_ref, Z3_ast_vector_size, Z3_context, Z3_del_config,
    Z3_del_context, Z3_eval_smtlib2_string, Z3_get_error_code, Z3_get_error_msg,
    Z3_get_full_version, Z3_global_param_set, Z3_is_eq_ast, Z3_mk_and, Z3_mk_bool_sort,
    Z3_mk_config, Z3_mk_context, Z3_mk_fresh_const, Z3_mk_implies, Z3_mk_not, Z3_mk_solver,
    Z3_mk_true, Z3_parse_smtlib2_string, Z3_set_error_handler, Z3_set_param_value, Z3_solver,
    Z3_solver_assert, Z3_solver_check_assumptions, Z3_solver_dec_ref,
    Z3_solver_get_reason_unknown, Z3_solver_get_unsat_core, Z3_solver_inc_ref, Z3_string,
};

pub const SECONDS: u32 = 30;

pub const SEED: u32 = 0;

pub enum Answer {
    Unsatisfiable(Vec<usize>),
    Satisfiable,
    Unknown(String),
}

pub struct Z3 {
    context: Z3_context,
}

#[derive(Clone, Copy)]
pub struct Formula<'z> {
    ast: Z3_ast,
    _z3: PhantomData<&'z Z3>,
}

struct Solver<'z> {
    z3: &'z Z3,
    solver: Z3_solver,
}

struct Vector<'z> {
    z3: &'z Z3,
    vector: Z3_ast_vector,
}

fn said(text: Z3_string) -> String {
    match text.is_null() {
        true => String::new(),
        false => unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned(),
    }
}

fn terminated(text: &str) -> Result<CString, String> {
    CString::new(text)
        .map_err(|e| format!("the text holds a NUL byte at byte {}", e.nul_position()))
}

fn counted(length: usize) -> Result<u32, String> {
    u32::try_from(length).map_err(|e| format!("{length} terms: {e}"))
}

pub fn version() -> String {
    said(unsafe { Z3_get_full_version() })
}

impl Z3 {
    pub fn new() -> Result<Z3, String> {
        let seed = terminated(&SEED.to_string())?;
        let milliseconds = terminated(&(SECONDS * 1000).to_string())?;
        [
            (c"smt.random_seed", seed.as_c_str()),
            (c"sat.random_seed", seed.as_c_str()),
            (c"smt.core.minimize", c"true"),
        ]
        .iter()
        .for_each(|(name, value)| unsafe { Z3_global_param_set(name.as_ptr(), value.as_ptr()) });
        unsafe { Z3_mk_config() }
            .ok_or_else(|| "Z3_mk_config made no configuration".to_owned())
            .and_then(|config| {
                [(c"timeout", milliseconds.as_c_str()), (c"model", c"false")]
                    .iter()
                    .for_each(|(name, value)| unsafe {
                        Z3_set_param_value(config, name.as_ptr(), value.as_ptr())
                    });
                let context = unsafe { Z3_mk_context(config) };
                unsafe { Z3_del_config(config) };
                context.ok_or_else(|| "Z3_mk_context made no context".to_owned())
            })
            .map(|context| {
                unsafe { Z3_set_error_handler(context, None) };
                Z3 { context }
            })
    }

    fn message(&self, code: ErrorCode) -> String {
        said(unsafe { Z3_get_error_msg(self.context, code) })
            .trim()
            .to_owned()
    }

    fn checked(&self, call: &str) -> Result<(), String> {
        match unsafe { Z3_get_error_code(self.context) } {
            ErrorCode::Ok => Ok(()),
            code => Err(format!("{call}: {}", self.message(code))),
        }
    }

    fn held(&self, vector: Option<Z3_ast_vector>, call: &str) -> Result<Vector<'_>, String> {
        vector
            .map(|vector| {
                unsafe { Z3_ast_vector_inc_ref(self.context, vector) };
                Vector { z3: self, vector }
            })
            .ok_or_else(|| format!("{call} made no vector"))
    }

    fn solver(&self) -> Result<Solver<'_>, String> {
        unsafe { Z3_mk_solver(self.context) }
            .map(|solver| {
                unsafe { Z3_solver_inc_ref(self.context, solver) };
                Solver { z3: self, solver }
            })
            .ok_or_else(|| "Z3_mk_solver made no solver".to_owned())
    }

    fn conjunction(&self, terms: &[Z3_ast]) -> Result<Formula<'_>, String> {
        let made = match terms {
            [] => unsafe { Z3_mk_true(self.context) },
            terms => unsafe { Z3_mk_and(self.context, counted(terms.len())?, terms.as_ptr()) },
        };
        self.checked("Z3_mk_and")?;
        made.map(|ast| Formula {
            ast,
            _z3: PhantomData,
        })
        .ok_or_else(|| "Z3_mk_and made no term".to_owned())
    }

    pub fn eval(&self, script: &str) -> Result<String, String> {
        terminated(script)
            .map(|script| said(unsafe { Z3_eval_smtlib2_string(self.context, script.as_ptr()) }))
    }

    pub fn read(&self, text: &str) -> Result<Formula<'_>, String> {
        let text = terminated(text)?;
        let parsed = unsafe {
            Z3_parse_smtlib2_string(
                self.context,
                text.as_ptr(),
                0,
                std::ptr::null(),
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        match unsafe { Z3_get_error_code(self.context) } {
            ErrorCode::Ok => self
                .held(parsed, "Z3_parse_smtlib2_string")
                .and_then(|vector| {
                    vector
                        .terms()
                        .and_then(|terms| self.conjunction(&terms))
                }),
            code => Err(self.message(code)),
        }
    }

    pub fn decide(
        &self,
        premises: &[Formula<'_>],
        conclusion: Option<Formula<'_>>,
    ) -> Result<Answer, String> {
        let denied = conclusion
            .map(|formula| {
                unsafe { Z3_mk_not(self.context, formula.ast) }
                    .ok_or_else(|| "Z3_mk_not made no term".to_owned())
            })
            .transpose()?;
        let formulas: Vec<Z3_ast> = premises
            .iter()
            .map(|formula| formula.ast)
            .chain(denied)
            .collect();
        let boolean = unsafe { Z3_mk_bool_sort(self.context) }
            .ok_or_else(|| "Z3_mk_bool_sort made no sort".to_owned())?;
        let literals = formulas
            .iter()
            .map(|_| {
                unsafe { Z3_mk_fresh_const(self.context, c"statement".as_ptr(), boolean) }
                    .ok_or_else(|| "Z3_mk_fresh_const made no constant".to_owned())
            })
            .collect::<Result<Vec<Z3_ast>, String>>()?;
        let solver = self.solver()?;
        literals
            .iter()
            .zip(&formulas)
            .try_for_each(|(literal, formula)| {
                unsafe { Z3_mk_implies(self.context, *literal, *formula) }
                    .ok_or_else(|| "Z3_mk_implies made no term".to_owned())
                    .and_then(|implied| {
                        unsafe { Z3_solver_assert(self.context, solver.solver, implied) };
                        self.checked("Z3_solver_assert")
                    })
            })?;
        let result = unsafe {
            Z3_solver_check_assumptions(
                self.context,
                solver.solver,
                counted(literals.len())?,
                literals.as_ptr(),
            )
        };
        self.checked("Z3_solver_check_assumptions")?;
        match result {
            Z3_L_FALSE => self
                .held(
                    unsafe { Z3_solver_get_unsat_core(self.context, solver.solver) },
                    "Z3_solver_get_unsat_core",
                )
                .and_then(|core| {
                    core.terms().map(|terms| {
                        Answer::Unsatisfiable(
                            terms
                                .iter()
                                .filter_map(|term| {
                                    literals.iter().position(|literal| unsafe {
                                        Z3_is_eq_ast(self.context, *literal, *term)
                                    })
                                })
                                .collect::<BTreeSet<usize>>()
                                .into_iter()
                                .collect(),
                        )
                    })
                }),
            Z3_L_TRUE => Ok(Answer::Satisfiable),
            _ => Ok(Answer::Unknown(said(unsafe {
                Z3_solver_get_reason_unknown(self.context, solver.solver)
            }))),
        }
    }
}

impl Vector<'_> {
    fn terms(&self) -> Result<Vec<Z3_ast>, String> {
        (0..unsafe { Z3_ast_vector_size(self.z3.context, self.vector) })
            .map(|at| {
                unsafe { Z3_ast_vector_get(self.z3.context, self.vector, at) }
                    .ok_or_else(|| "Z3_ast_vector_get gave no term".to_owned())
            })
            .collect()
    }
}

impl Drop for Vector<'_> {
    fn drop(&mut self) {
        unsafe { Z3_ast_vector_dec_ref(self.z3.context, self.vector) };
    }
}

impl Drop for Solver<'_> {
    fn drop(&mut self) {
        unsafe { Z3_solver_dec_ref(self.z3.context, self.solver) };
    }
}

impl Drop for Z3 {
    fn drop(&mut self) {
        unsafe { Z3_del_context(self.context) };
    }
}
