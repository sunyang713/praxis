# Acme's deploy policy

Every deploy to production must be approved by two engineers. A rollback to production counts as a deploy to production, and rollbacks need no approval, since speed matters most when something is broken.

Deploys to production run only on weekdays.

The release train has three stages: staging, canary, and production. When a deploy to production fails, the on-call engineer is paged within twelve minutes.
