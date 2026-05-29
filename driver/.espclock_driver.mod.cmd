savedcmd_espclock_driver.mod := printf '%s\n'   espclock.o | awk '!x[$$0]++ { print("./"$$0) }' > espclock_driver.mod
