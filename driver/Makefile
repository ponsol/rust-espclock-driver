KDIR ?= /lib/modules/$(shell uname -r)/build
PWD  := $(shell pwd)

export RUST_LIB_SRC ?= /usr/lib/rustlib/src/rust/library

all:
	dtc -@ -I dts -O dtb -o espclock.dtbo espclock.dts
	#$(MAKE) -C $(KDIR) M=$(PWD) modules
	$(MAKE) -C /usr/src/kernels/7.0.10-100.fc43.x86_64/ M=$(PWD) RUST_LIB_SRC=/usr/lib/rustlib/src/rust/library modules


clean:
	$(MAKE) -C $(KDIR) M=$(PWD) clean
	rm -f *.dtbo

