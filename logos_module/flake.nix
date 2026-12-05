{
  description = "membership_allocation_client_module: RLN membership allocation client as a Logos Core Rust SDK module";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/v0.1.11";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/v0.2.12";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/v0.5.2";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/01d0ffca3e6590feed0ac67a0f00dc07cc32cc5f";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/3e10bbaa19e8d82def2f1690e0ab02929846467a";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logosd-nim.follows = "logosd-nim";
    };
    nim-libp2p.url = "github:vacp2p/nim-libp2p/e111fe4847c7789e3ed3d6cc123bdac5e11ce525";
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      logos-sdk-common,
      logos-sdk-nim,
      logos-core-nim,
      logosd-nim,
      logos-sdk-rust,
      nim-libp2p,
    }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      outputsFor =
        system:
        import ./nix/outputs.nix {
          inherit system;
          logosSdkCommon = logos-sdk-common;
          logosSdk = logos-sdk-nim;
          logosCore = logos-core-nim;
          logosdNim = logosd-nim;
          logosSdkRust = logos-sdk-rust;
          nimLibp2p = nim-libp2p;
          pkgs = import nixpkgs {
            inherit system;
            overlays = [
              (import "${logos-sdk-common}/nix/nim-overlay.nix")
              logos-sdk-rust.inputs.rust-overlay.overlays.default
            ];
          };
          root = ./..;
        };
    in
    {
      packages = lib.genAttrs systems (system: (outputsFor system).packages);
      checks = lib.genAttrs systems (system: (outputsFor system).checks);
    };
}
