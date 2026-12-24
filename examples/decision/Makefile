PRAXIS := praxis
lena = $(shell $(PRAXIS) key --public lena)
omar = $(shell $(PRAXIS) key --public omar)
reader = $(word 2,$(shell grep $(firstword $(shell shasum -a 256 machines/reader)) .praxis/views/default))

store: programs
	$(PRAXIS) claim --key lena "Only one process at a time reads or writes the build cache."
	$(PRAXIS) claim --key lena "SQLite fits the access pattern of any store that only one process at a time reads or writes."
	$(PRAXIS) claim --key lena "SQLite fits the build cache's access pattern."
	$(PRAXIS) claim --key lena "The build cache holds 3 GB of data."
	$(PRAXIS) claim --key lena "An SQLite database can hold up to 281 TB."
	$(PRAXIS) claim --key lena "An SQLite database can hold the build cache's data."
	$(PRAXIS) claim --key lena "The build cache costs the team 40 dollars a month, all of it for its Redis server."
	$(PRAXIS) claim --key lena "A build cache on SQLite would cost the team nothing a month."
	$(PRAXIS) claim --key lena "Moving the build cache to SQLite saves the team 40 dollars a month."
	$(PRAXIS) claim --key lena "The team moves the build cache from Redis to SQLite."
	$(PRAXIS) claim --key lena --premise px-1 --premise px-2 --conclusion px-3
	$(PRAXIS) claim --key lena --premise px-5 --premise px-4 --conclusion px-6
	$(PRAXIS) claim --key lena --premise px-8 --premise px-7 --conclusion px-9
	$(PRAXIS) claim --key lena --premise px-9 --premise px-3 --premise px-6 --conclusion px-10
	$(PRAXIS) claim --key omar "Twelve CI runners on separate machines write to the build cache at the same time, over a network file system."
	$(PRAXIS) claim --key omar "SQLite does not fit the access pattern of a store that several machines write at the same time over a network file system."
	$(PRAXIS) claim --key omar --premise px-1 --premise px-15
	$(PRAXIS) claim --key omar "SQLite does not fit the build cache's access pattern."
	$(PRAXIS) claim --key omar --premise px-15 --premise px-16 --conclusion px-18
	$(PRAXIS) claim --key omar --premise px-18 --premise px-3
	$(PRAXIS) view trust --name "a reader of the statements" $(reader)
	$(PRAXIS) view assign $(reader) '(minus (image (converse premise) *) px-14)'
	$(PRAXIS) work px-11 px-12 px-13
	$(PRAXIS) work px-17 px-19 px-20
	$(PRAXIS) view goal px-10
	$(PRAXIS) view trust $(lena) $(omar)
	$(PRAXIS) view trust --name "Lena" $(lena)
	$(PRAXIS) view trust --name "Omar" $(omar)
	$(PRAXIS) view trust --view without-omar --name "Lena" $(lena)
	$(PRAXIS) view trust --view without-omar --name "a reader of the statements" $(reader)
	$(PRAXIS) view goal --view without-omar px-10

programs: keys
	$(PRAXIS) view machine machines/reader

keys:
	$(PRAXIS) init
	$(PRAXIS) key lena
	$(PRAXIS) key omar

.PHONY: store programs keys
