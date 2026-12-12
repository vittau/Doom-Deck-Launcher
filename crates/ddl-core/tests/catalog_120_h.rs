//! Spec 120 worker H: offline identity tests for the curated Ultimate Doom in
//! Name Only, Italo-Doom, Demonfear, Tech Gone Bad, Phobos Mission Control,
//! Neon Overdrive, Formless Mother and Legacy of Rust recipes.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-h.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`). Master Levels is absent
//! on purpose; the research file records why the current import flow cannot
//! express it without a code change or an uninspected hash.

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const DOWNLOADS: [&str; 7] = [
    "demonfear",
    "formless-mother",
    "italo-doom",
    "neon-overdrive",
    "phobos-mission-control",
    "tech-gone-bad",
    "ultimate-doom-in-name-only",
];

fn resolved(alias: ComplevelAlias, game: Game) -> u8 {
    match alias {
        ComplevelAlias::Vanilla => game.vanilla_complevel(),
        ComplevelAlias::Boom => 9,
        ComplevelAlias::Mbf => 11,
        ComplevelAlias::Mbf21 => 21,
    }
}

fn recipe<'a>(catalog: &'a Catalog, id: &str) -> &'a Recipe {
    catalog
        .recipe(id)
        .unwrap_or_else(|| panic!("{id} must be embedded"))
}

/// The seven downloaded recipes and the player-supplied Legacy of Rust entry
/// load from the embedded catalog. Master Levels stays out.
#[test]
fn assigned_recipes_embed_without_skips() {
    let catalog = Catalog::embedded();
    assert!(
        catalog.skipped.is_empty(),
        "the shipped catalog must be clean: {:?}",
        catalog.skipped
    );

    for id in DOWNLOADS {
        let matches = catalog
            .recipes
            .iter()
            .filter(|held| held.recipe.id == id)
            .count();
        assert_eq!(matches, 1, "{id} must appear exactly once");
    }
    assert_eq!(
        catalog
            .recipes
            .iter()
            .filter(|held| held.recipe.id == "legacy-of-rust")
            .count(),
        1
    );
    assert!(
        catalog.recipe("master-levels").is_none(),
        "Master Levels has no recipe; see reference-120-h.md §9"
    );
}

/// R2: package and member identities are frozen from the inspected bytes.
#[test]
fn assigned_packages_and_members_keep_their_inspected_bytes() {
    struct Member {
        id: &'static str,
        path: &'static str,
        size: u64,
        sha256: &'static str,
        keep: bool,
    }
    struct Expected {
        id: &'static str,
        package_size: u64,
        package_sha256: &'static str,
        idgames_path: &'static str,
        urls: [&'static str; 3],
        members: &'static [Member],
    }

    let expected = [
        Expected {
            id: "ultimate-doom-in-name-only",
            package_size: 14_864_518,
            package_sha256: "8f234c836e332d9ca6114cdef5b99267097d5750f7f59eb2d0cd8e5759d387fb",
            idgames_path: "levels/doom/Ports/megawads/udino.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/megawads/udino.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/megawads/udino.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/megawads/udino.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "UDINO.wad",
                    size: 49_613_314,
                    sha256: "d108d4616ce7616b63263fb10853ca2d1067eaadd5427763317d0419d24bc54b",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "UDINO.txt",
                    size: 12_358,
                    sha256: "7ed6669936f05472e68c61cb10e6b844d315506d3a19c8e8025d0bcdcd83a58d",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "italo-doom",
            package_size: 1_706_048,
            package_sha256: "c805451797e4991a373a2ddaf13c87b24a6991577b5069248036ddc979e1288a",
            idgames_path: "levels/doom2/Ports/megawads/italo.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/italo.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/italo.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/italo.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "italo/italo.wad",
                    size: 5_732_961,
                    sha256: "381d12c6192e4744f2fe4eea077bb5621735ca3900cb699499265010e4bd9755",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "italo/italo.txt",
                    size: 2_384,
                    sha256: "7b7bd92067d538860148052430ff69aef53280ab72fd1d6a94a622507fc9fc56",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "demonfear",
            package_size: 756_547,
            package_sha256: "226b40ef8e0d0d691e9ebcff97991dbc752353c5a8100a7cf8445f0e8a7cd71a",
            idgames_path: "levels/doom2/megawads/dmonfear.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/dmonfear.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/dmonfear.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/dmonfear.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "Dmonfear.wad",
                    size: 1_938_809,
                    sha256: "6ce8b4b0e602140261a202180dbe7c317453b8f1991985258e503643caf2ee26",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "Dmonfear.txt",
                    size: 2_645,
                    sha256: "56db06c6e65b54ca12d474f56f15a0bd7eabf0a6c184991660667d9e46079d59",
                    keep: true,
                },
                Member {
                    id: "guide",
                    path: "Dfearlvl.txt",
                    size: 7_617,
                    sha256: "7e4bc1c7bfc0ecb973b98fce9e265cbc66790c403e6cd3baa24f7476496d4ade",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "tech-gone-bad",
            package_size: 220_162,
            package_sha256: "ac2f59b0f7218bad8a3958b87f829191f74f0a1dc327a1c5a9e9ae6fc47bba70",
            idgames_path: "levels/doom/Ports/d-f/e1m8b.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/d-f/e1m8b.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/d-f/e1m8b.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/d-f/e1m8b.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "e1m8b.wad",
                    size: 566_157,
                    sha256: "1771ee485a65e1b143032dbbf816ae0aa5c3fdfe56143adfb15ade05432aac5d",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "e1m8b.txt",
                    size: 2_967,
                    sha256: "6ac2f31058837de368a47d5f64426b64ff95f78a864ade0896c1607a885cdca1",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "phobos-mission-control",
            package_size: 93_472,
            package_sha256: "76da2342121be69557c969b866092c00b07514ca69447cd6d09e2a6c9a4b8fa5",
            idgames_path: "levels/doom/Ports/d-f/e1m4b.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/d-f/e1m4b.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/d-f/e1m4b.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/d-f/e1m4b.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "e1m4b.wad",
                    size: 237_271,
                    sha256: "c236b55419285421fb62d64f2d6849eebf5e4534dd012590b0342801ee9cf1e3",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "e1m4b.txt",
                    size: 3_060,
                    sha256: "9646de92d04f5183084c556089dafca553c2186265c1eaa097df2505d333f902",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "neon-overdrive",
            package_size: 31_198_554,
            package_sha256: "aacb54e095a84a467a83cdffd642182add72565893b40e6afe7cf8ca8182a2f1",
            idgames_path: "levels/doom2/Ports/megawads/neonover.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/neonover.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/neonover.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/neonover.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "NEONOVER.wad",
                    size: 85_099_703,
                    sha256: "5fb587de7bc6896b587e7893fc662f339b66a7ee85491d2e12c03689bb9bd3a8",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "NEONOVER.txt",
                    size: 10_545,
                    sha256: "2de8b2b8c0ed512b5bd11cc54786680b641350537a1f72969470c1098ddf2229",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "formless-mother",
            package_size: 36_465_833,
            package_sha256: "d55e5b8390f8d742654493626a73de05b8ed805c3d2b15cbecc3ac653726e950",
            idgames_path: "levels/doom2/Ports/d-f/formless.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/d-f/formless.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/d-f/formless.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/d-f/formless.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "Formless.wad",
                    size: 54_966_351,
                    sha256: "73adcca0e1f8056a2755563bc144e34993ed4082bcf108edc697b5bb7fb3fe49",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "Formless.txt",
                    size: 4_706,
                    sha256: "db1c6e6a3d5905e64450e6492b8793972aa7c90bf37e9902e721617d5618e55a",
                    keep: true,
                },
            ],
        },
    ];

    let catalog = Catalog::embedded();
    for item in expected {
        let recipe = recipe(&catalog, item.id);
        assert_eq!(recipe.packages.len(), 1, "{}", item.id);
        let package = &recipe.packages[0];
        assert_eq!(package.id, "free");
        assert_eq!(package.kind, PackageKind::Zip);
        assert_eq!(package.size, item.package_size, "{}", item.id);
        assert_eq!(package.sha256, item.package_sha256, "{}", item.id);
        assert_eq!(package.idgames_path.as_deref(), Some(item.idgames_path));
        assert_eq!(package.urls, item.urls, "{}", item.id);
        assert_eq!(package.members.len(), item.members.len(), "{}", item.id);
        for (got, want) in package.members.iter().zip(item.members) {
            assert_eq!(got.id, want.id, "{}", item.id);
            assert_eq!(got.path, want.path, "{}", item.id);
            assert_eq!(got.size, want.size, "{}", item.id);
            assert_eq!(got.sha256, want.sha256, "{}", item.id);
            assert_eq!(got.keep, want.keep, "{}", item.id);
        }
    }
}

/// R2: base game, port family and complevel come from the release text and the
/// DSDA demo record, not from the /idgames directory.
#[test]
fn assigned_recipes_keep_their_base_game_and_complevel() {
    struct Expected {
        id: &'static str,
        game: Game,
        variants: &'static [&'static str],
        family: PortFamily,
        alias: ComplevelAlias,
    }
    let expected = [
        Expected {
            id: "ultimate-doom-in-name-only",
            game: Game::Doom,
            variants: &[
                "doom-1.9ud",
                "doom-1.9ud-kex-2024-08-06",
                "doom-1.9ud-kex-2024-10-01",
            ],
            family: PortFamily::LimitRemoving,
            alias: ComplevelAlias::Vanilla,
        },
        Expected {
            id: "italo-doom",
            game: Game::Doom2,
            variants: &[],
            family: PortFamily::Boom,
            alias: ComplevelAlias::Boom,
        },
        Expected {
            id: "demonfear",
            game: Game::Doom2,
            variants: &[],
            family: PortFamily::Vanilla,
            alias: ComplevelAlias::Vanilla,
        },
        Expected {
            id: "tech-gone-bad",
            game: Game::Doom,
            variants: &[],
            family: PortFamily::LimitRemoving,
            alias: ComplevelAlias::Vanilla,
        },
        Expected {
            id: "phobos-mission-control",
            game: Game::Doom,
            variants: &[],
            family: PortFamily::LimitRemoving,
            alias: ComplevelAlias::Vanilla,
        },
        Expected {
            id: "neon-overdrive",
            game: Game::Doom2,
            variants: &[],
            family: PortFamily::Mbf21,
            alias: ComplevelAlias::Mbf21,
        },
        Expected {
            id: "formless-mother",
            game: Game::Doom2,
            variants: &[],
            family: PortFamily::Mbf21,
            alias: ComplevelAlias::Mbf21,
        },
        Expected {
            id: "legacy-of-rust",
            game: Game::Doom2,
            variants: &[],
            family: PortFamily::Mbf21,
            alias: ComplevelAlias::Mbf21,
        },
    ];

    let catalog = Catalog::embedded();
    for item in expected {
        let recipe = recipe(&catalog, item.id);
        assert_eq!(recipe.base_game.game, item.game, "{}", item.id);
        assert_eq!(
            recipe
                .base_game
                .variants
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            item.variants,
            "{}",
            item.id
        );
        assert_eq!(recipe.compatibility.family, item.family, "{}", item.id);
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(item.alias),
            "{}",
            item.id
        );
        assert_eq!(
            resolved(item.alias, item.game),
            match item.alias {
                ComplevelAlias::Vanilla => item.game.vanilla_complevel(),
                ComplevelAlias::Boom => 9,
                ComplevelAlias::Mbf => 11,
                ComplevelAlias::Mbf21 => 21,
            },
            "{} complevel number",
            item.id
        );
        assert_eq!(recipe.compatibility.engine.range, "=0.30.1");
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert_eq!(recipe.verification.engine_version, "0.30.1");
    }
}

/// R2: one required map WAD. Embedded patches are not loaded a second time.
#[test]
fn assigned_downloads_load_only_the_map_wad() {
    let catalog = Catalog::embedded();
    for id in DOWNLOADS {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.components.len(), 1, "{id}");
        let main = &recipe.components[0];
        assert_eq!(main.id, "main");
        assert!(!main.optional && main.default, "{id} main is required");
        assert_eq!(main.position, 1, "{id}");
        assert!(!main.user_supplied, "{id} is a download");
        assert_eq!(main.members.len(), 1, "{id}");
        assert_eq!(main.members[0].package.as_deref(), Some("free"));
        assert_eq!(main.members[0].member.as_deref(), Some("maps"));
        assert_eq!(main.members[0].role, Role::Maps);

        let order = recipe
            .load_order(&[])
            .unwrap_or_else(|error| panic!("{id} default order: {error}"));
        assert_eq!(order.files.len(), 1, "{id}");
        assert_eq!(order.files[0].role, Role::Maps, "{id}");
        assert!(
            order.deh.is_empty(),
            "{id} must not load an external DEHACKED patch twice"
        );
    }
}

/// R4: Legacy of Rust is one imported id1.wad, with no download and no claimed hash.
#[test]
fn legacy_of_rust_is_one_unhashed_player_import() {
    let catalog = Catalog::embedded();
    let recipe = recipe(&catalog, "legacy-of-rust");
    assert!(recipe.packages.is_empty(), "DDL never downloads id1.wad");
    assert!(recipe.permission.contains("No redistribution permission"));
    assert_eq!(recipe.components.len(), 1);
    let main = &recipe.components[0];
    assert!(main.user_supplied);
    assert!(!main.optional && main.default);
    assert_eq!(main.position, 1);
    assert!(main.known_sha256.is_empty(), "no inspected hash to claim");
    let obtain = main.obtain.as_deref().expect("import instructions");
    assert!(obtain.to_ascii_lowercase().contains("id1.wad"));
    assert_eq!(main.members.len(), 1);
    assert_eq!(main.members[0].role, Role::Maps);
    assert!(main.members[0].package.is_none());
    assert!(main.members[0].member.is_none());

    let order = recipe
        .load_order(&[])
        .expect("the required import loads by default");
    assert_eq!(order.files.len(), 1);
    assert_eq!(order.files[0].role, Role::Maps);
    assert!(order.deh.is_empty());

    let excluded = recipe
        .progress
        .as_ref()
        .map(|progress| progress.exclude_maps.as_slice())
        .unwrap_or(&[]);
    assert_eq!(excluded, ["MAP99"]);
    assert!(
        recipe.verification.notes.contains("Test Map Please Ignore"),
        "the exclusion cites the author's map name"
    );
    assert!(recipe.verification.notes.contains("v0.30.1cl21"));
}

/// R3: tags are the reviewed vocabulary, with the Cacowards year when earned.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], Option<&str>); 8] = [
        (
            "ultimate-doom-in-name-only",
            &["cacowards", "challenging", "community-projects", "megawad"],
            Some("cacowards/2023"),
        ),
        ("italo-doom", &["challenging", "classics"], None),
        ("demonfear", &["classics", "megawad"], None),
        (
            "tech-gone-bad",
            &["cacowards", "classics", "episode", "official"],
            Some("cacowards/2016"),
        ),
        ("phobos-mission-control", &["episode", "official"], None),
        (
            "neon-overdrive",
            &["cacowards", "community-projects"],
            Some("cacowards/2025"),
        ),
        (
            "formless-mother",
            &["cacowards", "challenging", "episode"],
            Some("cacowards/2024"),
        ),
        ("legacy-of-rust", &["official"], None),
    ];

    for (id, expected, year) in cases {
        let recipe = recipe(&catalog, id);
        let mut tags = recipe.tags.clone();
        tags.sort_unstable();
        assert_eq!(
            tags.iter().map(String::as_str).collect::<Vec<_>>(),
            expected,
            "{id} tags"
        );
        if let Some(year) = year {
            assert!(
                recipe.verification.notes.contains(year),
                "{id} cites its Cacowards page ({year})"
            );
        } else {
            assert!(
                !recipe.verification.notes.contains("cacowards/"),
                "{id} must not cite a Cacoward year it did not earn"
            );
        }
        for tag in &recipe.tags {
            assert!(
                catalog.tags.get(tag).is_some(),
                "{id} uses reviewed vocabulary only"
            );
        }
    }
}

/// Pistol starts are recorded only where the authors asked for them.
#[test]
fn pistol_starts_follow_the_authors() {
    let catalog = Catalog::embedded();
    for id in ["ultimate-doom-in-name-only", "neon-overdrive"] {
        assert_eq!(
            recipe(&catalog, id).compatibility.runtime.pistol_start,
            Some(true),
            "{id}"
        );
    }
    for id in [
        "italo-doom",
        "demonfear",
        "tech-gone-bad",
        "phobos-mission-control",
        "formless-mother",
        "legacy-of-rust",
    ] {
        assert_eq!(
            recipe(&catalog, id).compatibility.runtime.pistol_start,
            None,
            "{id} has no author-stated pistol-start default"
        );
    }
}

/// Product copy stays in plain English. The port and lump evidence stays in verification.
#[test]
fn product_copy_stays_plain_english() {
    let catalog = Catalog::embedded();
    let banned = [
        "dehacked",
        "mapinfo",
        "complevel",
        "umapinfo",
        "lump",
        "boom",
        "vanilla",
        "limit-removing",
        "bex",
        "mbf21",
    ];
    let technical = [
        ("ultimate-doom-in-name-only", "umapinfo"),
        ("italo-doom", "bex"),
        ("demonfear", "vanilla"),
        ("tech-gone-bad", "limit-removing"),
        ("phobos-mission-control", "complevel"),
        ("neon-overdrive", "dehacked"),
        ("formless-mother", "mbf21"),
        ("legacy-of-rust", "mbf21"),
    ];

    for id in DOWNLOADS.iter().chain(["legacy-of-rust"].iter()) {
        let recipe = recipe(&catalog, id);
        let mut copy = vec![recipe.description.as_str()];
        copy.extend(recipe.components.iter().map(|c| c.description.as_str()));
        for text in &copy {
            assert!(!text.trim().is_empty(), "{id} copy is not empty");
            let lower = text.to_ascii_lowercase();
            for term in banned {
                assert!(
                    !lower.contains(term),
                    "{id} product copy leaks `{term}`: {text}"
                );
            }
        }
    }

    for (id, term) in technical {
        let recipe = recipe(&catalog, id);
        let evidence = format!(
            "{} {}",
            recipe.verification.notes,
            recipe.verification.limitations.join(" ")
        )
        .to_ascii_lowercase();
        assert!(
            evidence.contains(term),
            "{id} keeps `{term}` in verification evidence"
        );
    }
}
