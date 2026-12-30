# The programs `ratspeakd` and `ratspeakctl`, built from the source that the Ratspeak project released, without voice calls:
# the licence of rsLXST allows no use of it outside Ratspeak. Linked statically, so that they run on any Linux.
#
# To update them, take the version and the sum from the release's checksums-source.txt (`nix hash convert --hash-algo sha256
# --to sri <sum>`), change VERSION in rust-lib/core/src/lib.rs, the toolchain if dependency-set.json names another, and the
# source links in README.md and LICENSE-RATSPEAK.md. Then run tests/live.sh.
{ pkgs }:
let
  version = "1.0.3";
  target = "x86_64-unknown-linux-musl";
  toolchain = pkgs.rust-bin.stable."1.96.0".minimal.override { targets = [ target ]; };
  musl = pkgs.pkgsCross.musl64.stdenv.cc;
in
pkgs.stdenv.mkDerivation {
  pname = "ratspeakd";
  inherit version;
  src = pkgs.fetchurl {
    url = "https://github.com/ratspeak/ratspeak-core/releases/download/v${version}/RatspeakCore-v${version}-source.tar.gz";
    hash = "sha256-/za7mX3S2PpYCeulWiHUyerHBvluw+gy4z830zzwVS0=";
  };
  nativeBuildInputs = [ toolchain pkgs.perl ];

  CARGO_BUILD_TARGET = target;
  CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "${musl}/bin/${musl.targetPrefix}cc";
  CC_x86_64_unknown_linux_musl = "${musl}/bin/${musl.targetPrefix}cc";
  AR_x86_64_unknown_linux_musl = "${musl}/bin/${musl.targetPrefix}ar";
  # Ratspeak's own release links in one go, for which a small computer doesn't have the memory or the patience.
  CARGO_PROFILE_RELEASE_LTO = "off";
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "16";

  # It brings all crates, and .cargo/config.toml, which says so.
  buildPhase = ''
    runHook preBuild
    export HOME=$TMPDIR
    cd ratspeak-core
    build="-p ratspeak-host --no-default-features --features seed --offline --locked"
    if cargo tree $build -e normal,build --prefix none | grep -i lxst; then
      echo "rsLXST would be in it" >&2
      exit 1
    fi
    cargo build $build --release --bin ratspeakd --bin ratspeakctl -j $NIX_BUILD_CORES
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    install -Dm755 -t $out/bin target/${target}/release/ratspeakd target/${target}/release/ratspeakctl
    mkdir -p $out/share
    {
      for file in LICENSE NOTICE crates/ratspeak-bridge/LICENSE.md third_party/ring/LICENSE third_party/sqlcipher/LICENSE; do
        printf '\n## %s\n\n' "$file"
        sed 's/^/    /' "$file"
      done
    } >$out/share/licenses.md
    runHook postInstall
  '';
  # Nothing in them may point into the Nix store.
  dontFixup = true;
  doInstallCheck = true;
  installCheckPhase = ''
    for program in $out/bin/*; do
      if readelf -ld $program | grep -E 'INTERP|NEEDED'; then echo "$program is not static" >&2; exit 1; fi
    done
    [[ $(env -i $out/bin/ratspeakd --version) == "ratspeakd ${version}" ]]
  '';
}
