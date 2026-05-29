use kernel::prelude::*;
use kernel::{chrdev, file};
use kernel::platform;
use kernel::device::{Class, Device}; 

struct EspClockModule {
    _dev_registration: chrdev::Registration,
    _platform_driver: platform::Registration,
    _dev_class: Class,              
    _sysfs_device: Device,         
}

impl kernel::Module for EspClockModule {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("ESPClock: Initializing fully automated kernel module...\n");

        let dev_registration = chrdev::Registration::new_pinned(
            c_str!("espclock"),
            1,
            &mut chrdev::vtable::<EspClockFileOperations>(),
        )?;

        let dev_major_minor = dev_registration.dev_num();

        let dev_class = Class::new(c_str!("espclock_class"), _module)?;

        let sysfs_device = Device::create(
            &dev_class,
            None,            
            dev_major_minor, 
            None,            
            c_str!("espclock"),
        )?;

        let platform_driver = platform::Registration::new_pinned(
            c_str!("espclock_platform_driver"),
            &mut platform::vtable::<EspClockPlatformDriver>(),
        )?;

        pr_info!("ESPClock: System initialized. Node /dev/espclock has been auto-generated!\n");

        Ok(EspClockModule {
            _dev_registration,
            _platform_driver,
            _dev_class,
            _sysfs_device,
        })
    }
}

impl Drop for EspClockModule {
    fn drop(&mut self) {
        pr_info!("ESPClock: Node /dev/espclock destroyed. Resources safely unmapped.\n");
    }
}
