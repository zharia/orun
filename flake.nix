{
  description = "Ọ̀run — a portable, decentralised and migratable virtual-computer platform";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let
          pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.mkShell {
            name = "orun-dev";
            packages = with pkgs; [
              bash coreutils curl file findutils git git-lfs github-cli
              jq just pkg-config qemu rustc cargo rustfmt clippy
              rust-analyzer xorriso xz zstd
            ];
            shellHook = ''
              export ORUN_PROJECT_ROOT="$PWD"
              echo "Ọ̀run development environment"
              echo "Project root: $ORUN_PROJECT_ROOT"
              echo "Baseline shell only; Redox-specific dependencies remain to be validated."
            '';
          };
        });
    };
}
