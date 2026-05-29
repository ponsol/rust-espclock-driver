# rust-espclock-driver


## Devicce tree  file espclock.dts

 This device interacts with a clock using the clock-en pin 
 to start/stop the clock.  After the clock starts an interrupt 
 is received from the clock. External devices
 like ESP32 can be used to simulate  a clock.


##  Associated kernel device driver files are in ./driver

##  An user application to read from the device file in linux.
   

