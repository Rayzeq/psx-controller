{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  nativeBuildInputs = with pkgs.buildPackages; [
    avrdude
    ravedude
    pkgsCross.avr.buildPackages.gcc

    # For psx-bridge-linux
    pkg-config
    udev
  ];
}
