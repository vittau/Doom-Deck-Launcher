//! Spec 120 worker B: offline identity tests for the curated 2002: A Doom Odyssey,
//! Resurgence, Swift Death, Community Chest 2, Capybara, Whispers of Satan and
//! Sepia recipes.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-b.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "2002-a-doom-odyssey",
    "capybara",
    "community-chest-2",
    "resurgence",
    "sepia",
    "swift-death",
    "whispers-of-satan",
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

/// The seven assigned recipes load from the embedded catalog with no skipped
/// entry and no duplicate id.
#[test]
fn assigned_recipes_embed_without_skips() {
    let catalog = Catalog::embedded();
    assert!(
        catalog.skipped.is_empty(),
        "the shipped catalog must be clean: {:?}",
        catalog.skipped
    );

    for id in ASSIGNED {
        let matches = catalog
            .recipes
            .iter()
            .filter(|held| held.recipe.id == id)
            .count();
        assert_eq!(matches, 1, "{id} must appear exactly once");
    }
}

/// R2: package and member identities are frozen from the inspected bytes.
#[test]
fn assigned_packages_and_members_keep_their_inspected_bytes() {
    struct Expected {
        id: &'static str,
        package_size: u64,
        package_sha256: &'static str,
        idgames_path: &'static str,
        urls: [&'static str; 3],
        members: &'static [(&'static str, &'static str, u64, &'static str, bool)],
    }

    let expected = [
        Expected {
            id: "2002-a-doom-odyssey",
            package_size: 4_352_277,
            package_sha256: "8a7bcb6f760ddfd9c9c56416ff014fa43bc4ad3fb2b549df14835e981c45e24f",
            idgames_path: "levels/doom/Ports/megawads/2002ado.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/megawads/2002ado.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/megawads/2002ado.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/megawads/2002ado.zip",
            ],
            members: &[
                (
                    "maps",
                    "2002ado.wad",
                    13_098_973,
                    "da930fbe431441a09c223dd823f412110aa44cf9e378fa2ccecd314631775216",
                    false,
                ),
                (
                    "credits",
                    "2002ado.txt",
                    7_903,
                    "d1f17d2c914dd1572cf7cb6223b05e2e9ece6ba9624bad725994e82730ad50e5",
                    true,
                ),
            ],
        },
        Expected {
            id: "resurgence",
            package_size: 13_860_290,
            package_sha256: "4d3e4bfed4a1b6c21a764379fbc394fd660cab602e276102f2feaceb35259aaa",
            idgames_path: "levels/doom2/Ports/megawads/resurge.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/resurge.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/resurge.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/resurge.zip",
            ],
            members: &[
                (
                    "maps",
                    "Resurge.wad",
                    41_402_553,
                    "b27bf385627303bceebce519eb8063956a4f7278e4f296e09b4d3420150f7b5d",
                    false,
                ),
                (
                    "credits",
                    "Resurge.txt",
                    27_709,
                    "430924f8731235c349078dd467a48f9cbe96daf6e6aba232a2ae9a207276ce5d",
                    true,
                ),
            ],
        },
        Expected {
            id: "swift-death",
            package_size: 1_586_524,
            package_sha256: "54f52b19891ed0541c3d26bf1148cf747ab38c24ae38bbe65686058f94429125",
            idgames_path: "levels/doom2/Ports/megawads/swideath.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/swideath.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/swideath.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/swideath.zip",
            ],
            members: &[
                (
                    "maps",
                    "swideath.wad",
                    5_297_832,
                    "2740fab6a6ff2cd7447c6f372fa5d151ca5f187de9c2060aadf375a85b118db9",
                    false,
                ),
                (
                    "credits",
                    "swideath.txt",
                    3_820,
                    "06b4c4ebe2e8010090565219e4b250cc6851cca9b6282ab0a1e367c11c8511c5",
                    true,
                ),
            ],
        },
        Expected {
            id: "community-chest-2",
            package_size: 8_915_095,
            package_sha256: "db6bbb7f25ae6cc9ea420c60745dc11c6d408029f11ed84d06182f17ce434b54",
            idgames_path: "levels/doom2/Ports/megawads/cchest2.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/cchest2.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/cchest2.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/cchest2.zip",
            ],
            members: &[
                (
                    "maps",
                    "Cchest2.wad",
                    27_884_804,
                    "e6374138a727c538871f7eb8410a142c75b4f91b0874689f423b2eb50a4ca47a",
                    false,
                ),
                (
                    "credits",
                    "cchest2.txt",
                    3_652,
                    "de0b908b7cfdb58a52a7b10d82d79da3c5d1643c4e53ccace2c49f9f6a52ede7",
                    true,
                ),
            ],
        },
        Expected {
            id: "capybara",
            package_size: 12_550_478,
            package_sha256: "cf0afbaef16408fff42f28bd4f7aa0ac531cc31619cde01307c88a22e11889ba",
            idgames_path: "levels/doom2/Ports/megawads/capybara.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/capybara.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/capybara.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/capybara.zip",
            ],
            members: &[
                (
                    "maps",
                    "capybara.wad",
                    36_836_195,
                    "95000daf90595f540c4f7266c788cd5a00374197c7181c7215d9f5a402e2c6bc",
                    false,
                ),
                (
                    "credits",
                    "capybara.txt",
                    4_132,
                    "e171cbcc3a0d1e6155b66774141e4f8b470a48abef6998b1f3c74dda3eb12da9",
                    true,
                ),
                (
                    "guide",
                    "capybara_info.txt",
                    8_375,
                    "8bf0e49fa1efaa331a1ac610b77482fa6b606d1246d97eb5cbe52a488e69d8c5",
                    true,
                ),
            ],
        },
        Expected {
            id: "whispers-of-satan",
            package_size: 11_434_706,
            package_sha256: "b9caf90c6cb0a7e16d4834042a0b374765a1cc9015acc7a849553020ba19bd21",
            idgames_path: "levels/doom2/Ports/megawads/wos.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/wos.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/wos.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/wos.zip",
            ],
            members: &[
                (
                    "maps",
                    "WOS.wad",
                    37_101_320,
                    "2bae5d4b7632c7ab76fb3515a8819b7b95ffab744af295f8b5ec6f4d1df331c7",
                    false,
                ),
                (
                    "credits",
                    "WOS.txt",
                    6_844,
                    "d0844c6bb7f3e88115f5cf8d59d9a4fe47a2e305e579dcb185cb606f6c5d6d5a",
                    true,
                ),
                (
                    "readme",
                    "WOS_Readme.txt",
                    12_105,
                    "0a520f5dc35c9b3eaabdacdc114627c4070d019531609d29d5508453549a3066",
                    true,
                ),
                (
                    "changelog",
                    "wos_changelog.txt",
                    318,
                    "61b302a6aa403bc1937e2f62682521a74b6e536df34e19d25a84e73aae1e76ac",
                    true,
                ),
            ],
        },
        Expected {
            id: "sepia",
            package_size: 17_843_395,
            package_sha256: "07c4d7b722104d70f40286d66c34a08c870f60848d02fcbe0bc85965206abb5d",
            idgames_path: "levels/doom2/Ports/megawads/sepia.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/sepia.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/sepia.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/sepia.zip",
            ],
            members: &[
                (
                    "maps",
                    "sepia.wad",
                    45_831_728,
                    "a0ec30147fcb722ff8f26b9da35c1f3de869b05a719fcbfe4fea151cba3576de",
                    false,
                ),
                (
                    "credits",
                    "sepia.txt",
                    3_084,
                    "ef829989cbe7f38bf6b56499ea8a22e9a69455765ceeb013a1bbda4682f8c2e2",
                    true,
                ),
                (
                    "guide",
                    "sepia_extended_credits.txt",
                    30_624,
                    "5474eb0a99a5b4609c0b4709d888fd7cd7efba98a46cd6ed26b2af143b059b77",
                    true,
                ),
            ],
        },
    ];

    let catalog = Catalog::embedded();
    for expected in expected {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(recipe.packages.len(), 1, "{} uses one package", expected.id);
        let package = &recipe.packages[0];
        assert_eq!(package.id, "free");
        assert_eq!(package.kind, PackageKind::Zip);
        assert_eq!(package.size, expected.package_size, "{}", expected.id);
        assert_eq!(package.sha256, expected.package_sha256, "{}", expected.id);
        assert_eq!(
            package.idgames_path.as_deref(),
            Some(expected.idgames_path),
            "{}",
            expected.id
        );
        assert_eq!(package.urls, expected.urls, "{}", expected.id);
        assert_eq!(
            package.members.len(),
            expected.members.len(),
            "{}",
            expected.id
        );
        for (member, (id, path, size, sha256, keep)) in package.members.iter().zip(expected.members)
        {
            assert_eq!(member.id, *id, "{}", expected.id);
            assert_eq!(member.path, *path, "{}", expected.id);
            assert_eq!(member.size, *size, "{}", expected.id);
            assert_eq!(member.sha256, *sha256, "{}", expected.id);
            assert_eq!(member.keep, *keep, "{}", expected.id);
        }
        assert!(
            package
                .members
                .iter()
                .all(|member| !member.path.to_ascii_lowercase().ends_with(".deh")),
            "{} must not declare an external DEHACKED file",
            expected.id
        );
    }
}

/// R1/R2: base game and complevel come from the release text and lumps.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        (
            "2002-a-doom-odyssey",
            Game::Doom,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            3,
            Some(true),
        ),
        (
            "resurgence",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
            None,
        ),
        (
            "swift-death",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
            None,
        ),
        (
            "community-chest-2",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
            None,
        ),
        (
            "capybara",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
            None,
        ),
        (
            "whispers-of-satan",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
            None,
        ),
        (
            "sepia",
            Game::Doom2,
            PortFamily::Mbf21,
            ComplevelAlias::Mbf21,
            21,
            None,
        ),
    ];

    for (id, game, family, alias, resolved_complevel, ultimate_only) in cases {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.base_game.game, game, "{id} base game");
        if ultimate_only == Some(true) {
            assert_eq!(
                recipe.base_game.variants,
                [
                    "doom-1.9ud",
                    "doom-1.9ud-kex-2024-08-06",
                    "doom-1.9ud-kex-2024-10-01",
                ],
                "{id} needs Ultimate Doom, including the KEX re-release"
            );
        } else {
            assert!(
                recipe.base_game.variants.is_empty(),
                "{id} targets any variant of its game"
            );
        }
        assert_eq!(recipe.compatibility.family, family, "{id} port family");
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(alias),
            "{id} names the DSDA-Doom alias"
        );
        assert_eq!(
            resolved(alias, game),
            resolved_complevel,
            "{id} resolves the alias on this IWAD"
        );
        assert_eq!(recipe.compatibility.engine.range, "=0.30.1");
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert!(!recipe.verification.inspected.is_empty(), "{id}");
        assert!(!recipe.verification.limitations.is_empty(), "{id}");
        let date = recipe
            .original_release
            .unwrap_or_else(|| panic!("{id} records a first public release"));
        assert!(date.year >= 2002, "{id} year");
        assert!(
            date.month.is_some() && date.day.is_some(),
            "{id} day precision"
        );
    }
}

/// R2: main is the only component and loads exactly one WAD. Kept text is not loaded.
#[test]
fn assigned_recipes_load_one_main_wad_in_order() {
    let catalog = Catalog::embedded();
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.components.len(), 1, "{id}");
        let main = &recipe.components[0];
        assert_eq!(main.id, "main");
        assert!(!main.optional && main.default, "{id} main is required");
        assert_eq!(main.position, 1, "{id}");
        assert_eq!(main.members.len(), 1, "{id}");
        assert_eq!(main.members[0].package.as_deref(), Some("free"));
        assert_eq!(main.members[0].member.as_deref(), Some("maps"));
        assert_eq!(main.members[0].role, Role::Maps);

        let order = recipe
            .load_order(&[])
            .unwrap_or_else(|error| panic!("{id} default order: {error}"));
        assert_eq!(order.files.len(), 1, "{id}");
        assert_eq!(order.files[0].role, Role::Maps, "{id}");
        assert!(order.deh.is_empty(), "{id} must not load an external patch");

        if id == "capybara" {
            assert_eq!(recipe.compatibility.runtime.pistol_start, Some(true));
        } else {
            assert_eq!(recipe.compatibility.runtime.pistol_start, None, "{id}");
        }
    }
}

/// R3: tags are evidence-backed, and a Cacoward cites its year page.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], Option<&str>); 7] = [
        ("2002-a-doom-odyssey", &["challenging", "megawad"], None),
        (
            "resurgence",
            &["cacowards", "challenging", "classics", "megawad"],
            Some("cacowards/2014"),
        ),
        (
            "swift-death",
            &["cacowards", "challenging", "classics", "megawad"],
            Some("cacowards/2015"),
        ),
        (
            "community-chest-2",
            &["cacowards", "classics", "community-projects", "megawad"],
            Some("cacowards/2004"),
        ),
        (
            "capybara",
            &["cacowards", "challenging", "community-projects"],
            Some("cacowards/2022"),
        ),
        (
            "whispers-of-satan",
            &["cacowards", "classics", "megawad"],
            Some("cacowards/2009"),
        ),
        (
            "sepia",
            &["cacowards", "gimmick", "megawad"],
            Some("cacowards/2023"),
        ),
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
                "{id} must not cite a Cacoward it did not earn"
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

/// Product copy stays in plain English. Engine details stay in verification.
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
        "mbf",
    ];
    let technical_evidence = [
        ("2002-a-doom-odyssey", "vanilla"),
        ("resurgence", "mapinfo"),
        ("swift-death", "mapinfo"),
        ("community-chest-2", "dehacked"),
        ("capybara", "umapinfo"),
        ("whispers-of-satan", "mapinfo"),
        ("sepia", "complevel"),
    ];

    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        let mut copy = vec![recipe.description.as_str()];
        copy.extend(
            recipe
                .components
                .iter()
                .map(|component| component.description.as_str()),
        );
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

    for (id, term) in technical_evidence {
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
