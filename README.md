# STATUS: works, with exception of Fx0A, save states, recording

# CHIP-8-TAS-emu
Emulator for the CHIP-8 system. Does not aim to run in real time, instead opting to recieve stepping instuctions from the user.  Though, it does run in real time, just a lot slower than target HZ like 1200 or 700 for some games. (this is because the speed is locked to the speed of the raylib thread, multi threading would fix this, but i have not gotten around to it)

<img width="840" height="528" alt="image" src="https://github.com/user-attachments/assets/2176a0d9-62a9-405b-a376-b164b8a730f9" />

## Dependencies
raylib-rs (raylib obtained with cargo add raylib)

## Building
just
```shell
$ cargo build --release
```
in main directory.

## Using it

```shell
$ CHIP8-TAS-emu rom.ch8
```
