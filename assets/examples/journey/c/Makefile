# Set FATOORA to the folder where you extracted the fatoora-ffi-* archive.
FATOORA ?= fatoora
CFLAGS ?= -std=c11 -Wall -Wextra -O2

journey: main.c
	$(CC) $(CFLAGS) -I$(FATOORA)/include main.c $(FATOORA)/src/fatoora.c \
		-L$(FATOORA) -lfatoora_ffi -Wl,-rpath,$(abspath $(FATOORA)) -o $@

clean:
	rm -f journey
.PHONY: clean
