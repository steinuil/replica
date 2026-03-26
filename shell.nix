{ pkgs, ... }:
let
  # Manifest via Cargo.toml
  manifest = (pkgs.lib.importTOML ./Cargo.toml).package;

  libadwaita_1_9 = pkgs.libadwaita.overrideAttrs (finalAttrs: {
    version = "1.9.0";

    src = pkgs.fetchFromGitLab {
      domain = "gitlab.gnome.org";
      owner = "GNOME";
      repo = "libadwaita";
      tag = "1.9.0";
      hash = "sha256-JAKP8CjLCKGZvHoB26ih/J3xAru4wiVf/ObG0L8r4pY=";
    };

    propagatedBuildInputs = [
      gtk4_4_21
    ];
  });

  gtk4_4_21 = pkgs.gtk4.overrideAttrs {
    version = "4.21.1";

    src = pkgs.fetchurl {
      url = "mirror://gnome/sources/gtk/4.21/gtk-4.21.1.tar.xz";
      hash = "sha256-pqiZJ2zLuX/yV3Mdk0dN5onppPYqYwcbW/9P7q6LiVw=";
    };
  };
in
pkgs.stdenv.mkDerivation {
  name = "${manifest.name}-dev";

  # Compile time dependencies
  nativeBuildInputs = with pkgs; [
    # Nix
    nixd
    statix
    deadnix
    alejandra

    # Rust
    rustc
    cargo
    rustfmt
    clippy
    rust-analyzer
    cargo-watch

    # Other compile time dependencies
    openssl

    # Gnome related
    gtk4
    meson
    ninja
    # parted
    gettext
    appstream
    pkg-config
    gdk-pixbuf
    libadwaita
    gnome-desktop
    wrapGAppsHook4
    desktop-file-utils
    gobject-introspection
    gsettings-desktop-schemas
    rustPlatform.bindgenHook
  ];

  # Set Environment Variables
  RUST_BACKTRACE = "full";
  RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
  GSETTINGS_SCHEMA_DIR = "${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/gsettings-desktop-schemas-49.1/glib-2.0/schemas:${pkgs.gtk4}/share/gsettings-schemas/gtk4-4.22.0/glib-2.0/schemas";
}
