{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  name = "aurust-dev";

  buildInputs = with pkgs; [
    pkg-config
    alsa-lib
  ];
}
