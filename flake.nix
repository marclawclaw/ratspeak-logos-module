{
  description = "Logos ratspeak_node_module: a Ratspeak node for the modules that need one";

  inputs.logos-module-builder.url = "github:logos-co/logos-module-builder/0.4.0";

  outputs = inputs@{ logos-module-builder, ... }:
    let
      nixpkgs = logos-module-builder.inputs.nixpkgs;
      build = system: args: (logos-module-builder.lib.mkLogosModule args).packages.${system};
    in {
      # Only what the program is built for.
      packages = nixpkgs.lib.genAttrs [ "x86_64-linux" ] (system:
        let
          pkgs = import nixpkgs { inherit system; overlays = [ (import logos-module-builder.inputs.rust-overlay) ]; };
          ratspeak = import ./ratspeak.nix { inherit pkgs; };
          module = build system {
            # Only what is built, so that other changes don't rebuild it.
            src = nixpkgs.lib.fileset.toSource {
              root = ./.;
              fileset = nixpkgs.lib.fileset.unions [ ./CMakeLists.txt ./metadata.json ./module.lidl ./rust-lib ];
            };
            configFile = ./metadata.json;
            flakeInputs = inputs;
            # Beside the plugin, where it looks for it. The packager takes what is in lib/, and would rewrite a program that
            # isn't in an archive.
            postInstall = ''
              tar -czf $out/lib/ratspeakd.tar.gz --sort=name --mtime=@1 --owner=0 --group=0 -C ${ratspeak}/bin ratspeakd
              cat ${./LICENSE-RATSPEAK.md} ${ratspeak}/share/licenses.md >$out/lib/LICENSE-RATSPEAK.md
            '';
          };
        in
        module // {
          inherit ratspeak;
          test-caller-lgx = (build system {
            src = ./tests/caller;
            configFile = ./tests/caller/metadata.json;
            flakeInputs = inputs // { ratspeak_node_module.packages.${system} = module; };
          }).lgx;
        });
    };
}
