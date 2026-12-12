//! Spec 120 worker G: offline identity tests for Whitemare 2, Solar Struggle,
//! 2022: A Doom Odyssey, Tetanus, Dance on the Water, Return to Hadron and
//! Altars of Madness.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-g.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "2022-a-doom-odyssey",
    "altars-of-madness",
    "dance-on-the-water",
    "return-to-hadron",
    "solar-struggle",
    "tetanus",
    "whitemare-2",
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

/// Package and member identities are frozen from the inspected bytes.
#[test]
fn assigned_packages_and_members_keep_their_inspected_bytes() {
    struct Expected {
        id: &'static str,
        package_size: u64,
        package_sha256: &'static str,
        idgames_path: &'static str,
        urls: [&'static str; 3],
        members: [(&'static str, &'static str, u64, &'static str, bool); 3],
        member_count: usize,
    }

    let expected = [
        Expected {
            id: "whitemare-2",
            package_size: 43_518_449,
            package_sha256: "cb42223ddfa3fbe8099e049dfdf41da18522a2083361f2aeabece6aca3cd55ac",
            idgames_path: "levels/doom2/Ports/megawads/white2.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/white2.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/white2.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/white2.zip",
            ],
            members: [
                (
                    "maps",
                    "white2.wad",
                    81_645_310,
                    "9460a152f6e6d82c6556b127978cc968d54c061c42b2520b0584c5e02cadb3e0",
                    false,
                ),
                (
                    "credits",
                    "white2.txt",
                    7_314,
                    "44b3eacbe90bb6ad5f1ae19d77f48b8bde7a10cf462c3a7cc361b6c098d6f61d",
                    true,
                ),
                ("", "", 0, "", false),
            ],
            member_count: 2,
        },
        Expected {
            id: "solar-struggle",
            package_size: 10_930_592,
            package_sha256: "58dc0d2dd4b27cc646704eeb1b3f26f1e8d1065799b31fe2651a8dd47e352d2f",
            idgames_path: "levels/doom/Ports/megawads/sstruggle.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/megawads/sstruggle.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/megawads/sstruggle.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/megawads/sstruggle.zip",
            ],
            members: [
                (
                    "maps",
                    "sstruggle.wad",
                    36_469_633,
                    "6fefe1454c820e7243d29d8afecae7c4bda73e4650899d9617647786c1803631",
                    false,
                ),
                (
                    "credits",
                    "sstruggle.txt",
                    3_656,
                    "9350b99ffc00f203c14ea4a7c8ef7040e6c6f8a317c5d290bbcc93256e5e069e",
                    true,
                ),
                (
                    "roster",
                    "credits.txt",
                    3_454,
                    "f6d33eb3734df5550d5825cabb162d26f07bce63055be3e2ca0accdf52c2063f",
                    true,
                ),
            ],
            member_count: 3,
        },
        Expected {
            id: "2022-a-doom-odyssey",
            package_size: 14_156_946,
            package_sha256: "51dc7b099279fe58716bcac4f18f7565a2a8e2bbe68e3c9c860a040c3113919a",
            idgames_path: "levels/doom/Ports/megawads/2022ado.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/megawads/2022ado.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/megawads/2022ado.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/megawads/2022ado.zip",
            ],
            members: [
                (
                    "maps",
                    "2022ado.wad",
                    46_921_748,
                    "dc0077d682a85a807d86a6750099a148aec191f9a155935f1026015c5f5349fe",
                    false,
                ),
                (
                    "credits",
                    "2022ado.txt",
                    4_440,
                    "87f82b9472d638d4340b33d77e4047ce41a19e04b380a7a12088e31268846fd3",
                    true,
                ),
                (
                    "manual",
                    "2022readme.txt",
                    29_294,
                    "a0431db0c7efb6508bc1a6ec1e23da09fd371a080c2ef2b4a7b20a7a2c2ace57",
                    true,
                ),
            ],
            member_count: 3,
        },
        Expected {
            id: "tetanus",
            package_size: 5_199_017,
            package_sha256: "43b46b175ef1bc80ff58e434c10b6604c095fee78859a290aab75a50c236f59f",
            idgames_path: "levels/doom2/s-u/ttns.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/s-u/ttns.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/s-u/ttns.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/s-u/ttns.zip",
            ],
            members: [
                (
                    "maps",
                    "TTNS.wad",
                    13_799_811,
                    "c89db9dd8494141ef57b1dd32843c66031d228f670c2197db5494be241bab6e7",
                    false,
                ),
                (
                    "credits",
                    "TTNS.txt",
                    4_323,
                    "8ea135e4b8985ee7d75165213feb50b7c3e47793735ebd2b1419674483f6f539",
                    true,
                ),
                (
                    "manual",
                    "README.TXT",
                    21_561,
                    "10725a415108b7b791f326362d28f3eb41f09f6d3551b78d23512b0268ed7bbf",
                    true,
                ),
            ],
            member_count: 3,
        },
        Expected {
            id: "dance-on-the-water",
            package_size: 14_304_260,
            package_sha256: "6244b66f3b038df9f90c971438a436a63fad7dd08c0f313f8413c9cbca511d47",
            idgames_path: "levels/doom2/Ports/d-f/dotw.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/d-f/dotw.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/d-f/dotw.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/d-f/dotw.zip",
            ],
            members: [
                (
                    "maps",
                    "dotw.wad",
                    42_520_867,
                    "fa30a4eb20e671c57a3ac55fc50101dbb2012f71cf0c39de3de6668f1bb15b1b",
                    false,
                ),
                (
                    "credits",
                    "dotw.txt",
                    3_071,
                    "fa1172248a7d1e0bb2c103f5f35cfb796b21f9ed4d7f71f6245c117b13ba3b09",
                    true,
                ),
                (
                    "guide",
                    "dotw_extra.txt",
                    4_272,
                    "555dc7602086e1cad17a0232f8b87c741941705d880af241288edbf42bfa7f18",
                    true,
                ),
            ],
            member_count: 3,
        },
        Expected {
            id: "return-to-hadron",
            package_size: 1_013_020,
            package_sha256: "cb1186dd06735c223abc52a12a4edadbe80b610c5258514be26c0a7ab4d47c6c",
            idgames_path: "levels/doom/Ports/g-i/hadron.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/Ports/g-i/hadron.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/Ports/g-i/hadron.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/Ports/g-i/hadron.zip",
            ],
            members: [
                (
                    "maps",
                    "hadronf.wad",
                    2_894_011,
                    "555688edf0a383e2b097405dcb7eb3c181d8bba65e56f23fb1ec7e7ce65837e1",
                    false,
                ),
                (
                    "credits",
                    "Hadronf.txt",
                    6_024,
                    "a39d47dad82d6fd66eea692a0e001bdafb3a53e6ed758cf281b80a48453a8594",
                    true,
                ),
                ("", "", 0, "", false),
            ],
            member_count: 2,
        },
        Expected {
            id: "altars-of-madness",
            package_size: 8_895_790,
            package_sha256: "0d5ed85db0e97341e4cf91babbb3e67d27e1cc8713f4a6299d703d9edb49b68b",
            idgames_path: "levels/doom2/Ports/a-c/aom.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/a-c/aom.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/a-c/aom.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/a-c/aom.zip",
            ],
            members: [
                (
                    "maps",
                    "aom.wad",
                    27_956_359,
                    "ba8b9e8dd721ed49852fd95bc1a17d3d0db05b02205fb4ce3a773b41c0d76ef1",
                    false,
                ),
                (
                    "credits",
                    "aom.txt",
                    3_506,
                    "fed3bdbcd31a3ea076d5be2331801e13f93f33d9a34ee6ee1803cc1cf08244e7",
                    true,
                ),
                ("", "", 0, "", false),
            ],
            member_count: 2,
        },
    ];

    let catalog = Catalog::embedded();
    for expected in expected {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(
            recipe.packages.len(),
            1,
            "{} uses one canonical package",
            expected.id
        );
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
        assert_eq!(
            package.urls, expected.urls,
            "{} lists only verified byte-identical mirrors",
            expected.id
        );
        assert_eq!(
            package.members.len(),
            expected.member_count,
            "{}",
            expected.id
        );
        for (member, (id, path, size, sha256, keep)) in package.members.iter().zip(expected.members)
        {
            assert_eq!(member.id, id, "{} member id", expected.id);
            assert_eq!(member.path, path, "{} case-exact member path", expected.id);
            assert_eq!(member.size, size, "{} member size", expected.id);
            assert_eq!(member.sha256, sha256, "{} member SHA-256", expected.id);
            assert_eq!(member.keep, keep, "{} keep flag", expected.id);
        }
        assert!(
            package
                .members
                .iter()
                .all(|member| !member.path.to_ascii_lowercase().ends_with(".deh")),
            "{} loads DEHACKED only from the WAD's embedded lump",
            expected.id
        );
    }
}

/// Base game and complevel come from the release text and the WAD, not from
/// the /idgames directory alone.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        (
            "whitemare-2",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        (
            "solar-struggle",
            Game::Doom,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            3,
        ),
        (
            "2022-a-doom-odyssey",
            Game::Doom,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        (
            "tetanus",
            Game::Doom2,
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            2,
        ),
        (
            "dance-on-the-water",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        (
            "return-to-hadron",
            Game::Doom,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            3,
        ),
        (
            "altars-of-madness",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
    ];

    for (id, game, family, alias, resolved_complevel) in cases {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.base_game.game, game, "{id} base game");
        assert!(
            recipe.base_game.variants.is_empty(),
            "{id} targets any variant of its game"
        );
        assert_eq!(recipe.compatibility.family, family, "{id} port family");
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(alias),
            "{id} names the correct DSDA-Doom alias"
        );
        assert_eq!(
            resolved(alias, game),
            resolved_complevel,
            "{id} resolves the alias on this IWAD"
        );
        assert_eq!(
            recipe.compatibility.engine.range, "=0.30.1",
            "{id} pins the inspected engine"
        );
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected,
            "{id} does not overclaim engine support"
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert!(!recipe.verification.inspected.is_empty(), "{id}");
        assert!(!recipe.verification.limitations.is_empty(), "{id}");
    }
}

/// Main is the only component and loads exactly one WAD, in order. An external
/// DEHACKED file is never a second loaded member.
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
        assert_eq!(
            order.files[0].package.as_deref(),
            Some("free"),
            "{id} package order"
        );
        assert_eq!(order.files[0].member.as_deref(), Some("maps"), "{id}");
        assert!(
            order.deh.is_empty(),
            "{id} must not load an external DEHACKED patch twice"
        );
    }
}

/// Tags are evidence-backed memberships, each with the cited Cacowards year.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], &str); 7] = [
        (
            "whitemare-2",
            &["cacowards", "classics", "community-projects", "megawad"],
            "cacowards/2014",
        ),
        (
            "solar-struggle",
            &["cacowards", "community-projects", "megawad"],
            "cacowards/2022",
        ),
        (
            "2022-a-doom-odyssey",
            &["cacowards", "community-projects", "megawad"],
            "cacowards/2022",
        ),
        (
            "tetanus",
            &["cacowards", "community-projects"],
            "cacowards/2023",
        ),
        (
            "dance-on-the-water",
            &["cacowards", "challenging"],
            "cacowards/2022",
        ),
        (
            "return-to-hadron",
            &["cacowards", "classics", "episode"],
            "cacowards/2015",
        ),
        ("altars-of-madness", &["cacowards"], "cacowards/2022"),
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
        assert!(
            recipe.verification.notes.contains(year),
            "{id} cites its Cacowards page ({year})"
        );
        for tag in &recipe.tags {
            assert!(
                catalog.tags.get(tag).is_some(),
                "{id} uses reviewed vocabulary only"
            );
        }
    }
}

/// Root and component descriptions stay in plain English. Engine, patch and
/// lump details remain in verification.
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
    ];
    let technical_evidence = [
        ("whitemare-2", "dehacked"),
        ("solar-struggle", "complevel"),
        ("2022-a-doom-odyssey", "umapinfo"),
        ("tetanus", "dehacked"),
        ("dance-on-the-water", "umapinfo"),
        ("return-to-hadron", "vanilla"),
        ("altars-of-madness", "boom"),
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
        for shot in &recipe.screenshots {
            assert!(
                !shot.credit.trim().is_empty(),
                "{id} screenshot is credited"
            );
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

/// Pistol starts are a typed suggestion only where the author requires them.
/// Ending maps that are not levels are excluded from the progress total.
#[test]
fn pistol_starts_and_progress_exclusions_follow_the_author() {
    let catalog = Catalog::embedded();
    let pistol = ["solar-struggle", "altars-of-madness"];
    let excluded = [
        ("tetanus", &["MAP11"][..]),
        ("altars-of-madness", &["MAP13"][..]),
    ];

    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        let want_pistol = pistol.contains(&id);
        assert_eq!(
            recipe.compatibility.runtime.pistol_start,
            want_pistol.then_some(true),
            "{id} pistol-start suggestion"
        );
        let maps = recipe
            .progress
            .as_ref()
            .map(|progress| {
                progress
                    .exclude_maps
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let expected = excluded
            .iter()
            .find(|(candidate, _)| *candidate == id)
            .map(|(_, maps)| *maps)
            .unwrap_or(&[]);
        assert_eq!(maps, expected, "{id} progress exclusions");
    }
}
