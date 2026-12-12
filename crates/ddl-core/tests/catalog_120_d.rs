//! Spec 120 worker D: offline identity tests for the curated 180 Minutes Pour
//! Vivre, Hardfest 2, Community Chest 4, Reverie, Stardate 20X7, Doom 404 and
//! Interception recipes. Deus Vult II was dropped (ZDoom MAPINFO is not applied
//! on a Doom II IWAD) and Interception is the assigned alternate.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-d.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "180-minutes-pour-vivre",
    "community-chest-4",
    "doom-404",
    "hardfest-2",
    "interception",
    "reverie",
    "stardate-20x7",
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

/// The six kept recipes load from the embedded catalog once each. The dropped
/// Deus Vult II id is not shipped.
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
    assert!(
        catalog.recipe("deus-vult-ii").is_none(),
        "deus-vult-ii was dropped and must not be embedded"
    );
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
            id: "180-minutes-pour-vivre",
            package_size: 10_032_263,
            package_sha256: "6dab268edd19bb78bea3634ceba57616a7993178ac37d876f43dbd947b67c263",
            idgames_path: "levels/doom2/Ports/megawads/180mpv.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/180mpv.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/180mpv.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/180mpv.zip",
            ],
            members: &[
                (
                    "maps",
                    "180mpv.wad",
                    27_109_683,
                    "3f6d15a75abc68e7fe156872f61f36cf7f0272b975750457f079cca355da40f9",
                    false,
                ),
                (
                    "bonus-maps",
                    "180mpv_b.wad",
                    3_692_084,
                    "da9ace996bd399b6b2adb2eb392eb4ec1f2f6c3fe30d086fbc8d81c65f065b49",
                    false,
                ),
                (
                    "credits",
                    "180mpv.txt",
                    3_297,
                    "b0021a17cd65bcf98a4907b5c10ba3a1a24094235b57c55bb2569d8102b5d73d",
                    true,
                ),
                (
                    "guide",
                    "180mpv_info.txt",
                    43_069,
                    "9133901544cba89d3eaa45b31388779eb71159f83e8e10d31bd0babef0964f38",
                    true,
                ),
                (
                    "bonus-credits",
                    "180mpv_b.txt",
                    13_286,
                    "3bf69378c203b8fb5d345fc778b72624bf8c231b80c86865a85b0151fb771a64",
                    true,
                ),
            ],
        },
        Expected {
            id: "hardfest-2",
            package_size: 39_377_906,
            package_sha256: "795e64adc0d26c8aa5b377c8311e9b4888dd84d725b29cd1df92156ea2632919",
            idgames_path: "levels/doom2/Ports/megawads/hardfest2.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/hardfest2.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/hardfest2.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/hardfest2.zip",
            ],
            members: &[
                (
                    "maps",
                    "hardfest2.wad",
                    141_367_270,
                    "0046e5c2991b80a27751341328be3b730ce8c155ffec9799002b5011bb4e40ed",
                    false,
                ),
                (
                    "credits",
                    "hardfest2.txt",
                    35_160,
                    "ffa17e69a37e44b50ba50a56a4b3d5eae1d67706b2ab222582d078036aeebd11",
                    true,
                ),
            ],
        },
        Expected {
            id: "community-chest-4",
            package_size: 23_538_160,
            package_sha256: "a696d7ce189ea612dfc50c29c499f3924c0bc22b2f5c7510f4db64105ad09f13",
            idgames_path: "levels/doom2/Ports/megawads/cchest4.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/cchest4.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/cchest4.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/cchest4.zip",
            ],
            members: &[
                (
                    "maps",
                    "cchest4.wad",
                    72_442_794,
                    "0cbe32b1a8604fd18264f0db6dc047c989fbba1e1e581c0ae199cc701c92a5a1",
                    false,
                ),
                (
                    "credits",
                    "cchest4.txt",
                    21_417,
                    "cca6c46b64effa0be90af4d5bca3c6753a8b737f27fd32b6c87fdf33f82a246b",
                    true,
                ),
                (
                    "changelog",
                    "changes.txt",
                    3_986,
                    "21d1087125fd39916168bf7815df3e58dfa79e03f703bcd013e1d3a6402c1732",
                    true,
                ),
            ],
        },
        Expected {
            id: "reverie",
            package_size: 4_249_440,
            package_sha256: "0e81809597c9119121ecb67fffb3eff8acd8fdae327ae3867e4d2df6de5eb009",
            idgames_path: "levels/doom2/megawads/reverie.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/reverie.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/reverie.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/reverie.zip",
            ],
            members: &[
                (
                    "maps",
                    "REVERIE.wad",
                    12_871_032,
                    "3e124d2bcf573bc77609d6d5b7f6aed8214df0f8c64135a765bda718be9a570b",
                    false,
                ),
                (
                    "credits",
                    "REVERIE.txt",
                    24_305,
                    "474824dc3b653f258fc30023ee734a3125b312dd2ab35423af05353ea2fda701",
                    true,
                ),
            ],
        },
        Expected {
            id: "stardate-20x7",
            package_size: 7_900_619,
            package_sha256: "d3c4e31327348feace4d3acda2dc44310ec93421816aeca80a71f8b641858cf5",
            idgames_path: "levels/doom2/Ports/s-u/sd20x7.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/s-u/sd20x7.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/s-u/sd20x7.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/s-u/sd20x7.zip",
            ],
            members: &[
                (
                    "maps",
                    "sd20x7/sd20x7.wad",
                    31_255_679,
                    "846d195bfaf36ba72d47288f29f47a69834def921c742f859aaacb1dcad90ea8",
                    false,
                ),
                (
                    "credits",
                    "sd20x7/sd20x7.txt",
                    10_233,
                    "c5a2fde1077415a7e9ab3da04de00b0925eaccbc3c1ae647ab7ba148416e29c8",
                    true,
                ),
            ],
        },
        Expected {
            id: "interception",
            package_size: 3_900_355,
            package_sha256: "07b6a762bec739378fb56b12283e5e3f00d1e14d9aa4d6da1beddc603cb8a35d",
            idgames_path: "levels/doom2/megawads/intercep.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/intercep.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/intercep.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/intercep.zip",
            ],
            members: &[
                (
                    "maps",
                    "intercep.wad",
                    13_246_604,
                    "72f4f8b9121efa32b149b4ce9de50856979de4010587b3daa740910dd72160b4",
                    false,
                ),
                (
                    "credits",
                    "intercep.txt",
                    29_508,
                    "b2323173a47e03f26908f8872b9b735ede797b6c7a3fa85b6e7086afc479dc0b",
                    true,
                ),
            ],
        },
        Expected {
            id: "doom-404",
            package_size: 1_097_423,
            package_sha256: "a06be54cb8c0885e85f793f3c91a63a37f842369414e3c2898b3ae8935e82ba6",
            idgames_path: "levels/doom2/megawads/doom404.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/doom404.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/doom404.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/doom404.zip",
            ],
            members: &[
                (
                    "maps",
                    "doom404.wad",
                    4_065_440,
                    "24d5c6ca0c7ae1bfd128dcb2f8bd1cd750dd214a5ee9dd8e6122d3ce20e66f03",
                    false,
                ),
                (
                    "credits",
                    "doom404.txt",
                    5_364,
                    "b86955230d92117469c5e2121653467cbc501cec14be1b28e7da7bb21aad8cc0",
                    true,
                ),
                (
                    "map-notes",
                    "D404MAPS.txt",
                    21_009,
                    "f628718aea3a52f3858d08770eafb5154245cdb0e7c642ceb59ff2c98fb222a2",
                    true,
                ),
                (
                    "music-notes",
                    "D404MUS.txt",
                    1_162,
                    "58aecaae7df7431efe8b681aaf5bfe0c27f8fb56a8e332227df259ed70f216e8",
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
            assert_eq!(member.id, *id, "{} member id", expected.id);
            assert_eq!(member.path, *path, "{} member path", expected.id);
            assert_eq!(member.size, *size, "{} member size", expected.id);
            assert_eq!(member.sha256, *sha256, "{} member sha256", expected.id);
            assert_eq!(member.keep, *keep, "{} keep", expected.id);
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

/// Base game, family and the alias that names the author's complevel on Doom II.
#[test]
fn assigned_recipes_name_doom2_and_the_author_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        (
            "180-minutes-pour-vivre",
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            2,
        ),
        ("hardfest-2", PortFamily::Boom, ComplevelAlias::Boom, 9),
        (
            "community-chest-4",
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        ("reverie", PortFamily::Vanilla, ComplevelAlias::Vanilla, 2),
        (
            "interception",
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            2,
        ),
        ("stardate-20x7", PortFamily::Boom, ComplevelAlias::Boom, 9),
        ("doom-404", PortFamily::Vanilla, ComplevelAlias::Vanilla, 2),
    ];

    for (id, family, alias, number) in cases {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.base_game.game, Game::Doom2, "{id}");
        assert!(recipe.base_game.variants.is_empty(), "{id}");
        assert_eq!(recipe.compatibility.family, family, "{id}");
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(alias),
            "{id}"
        );
        assert_eq!(resolved(alias, Game::Doom2), number, "{id}");
        assert_eq!(recipe.compatibility.engine.range, "=0.30.1", "{id}");
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected,
            "{id}"
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert!(!recipe.verification.inspected.is_empty(), "{id}");
        assert!(!recipe.verification.limitations.is_empty(), "{id}");
        assert!(
            recipe.compatibility.runtime.warp.is_none(),
            "{id} must not prescribe a warp"
        );
    }
}

/// Default load order is one maps WAD. The 180 bonus is a second maps file
/// only when the player enables it. No recipe loads an external patch.
#[test]
fn assigned_recipes_load_the_wad_and_not_an_external_patch() {
    let catalog = Catalog::embedded();
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        let main = recipe
            .components
            .iter()
            .find(|component| component.id == "main")
            .unwrap_or_else(|| panic!("{id} main"));
        assert!(!main.optional && main.default, "{id}");
        assert_eq!(main.position, 1, "{id}");
        assert_eq!(main.members.len(), 1, "{id}");
        assert_eq!(main.members[0].role, Role::Maps);

        let order = recipe
            .load_order(&[])
            .unwrap_or_else(|error| panic!("{id} default order: {error}"));
        assert_eq!(order.files.len(), 1, "{id}");
        assert_eq!(order.files[0].role, Role::Maps, "{id}");
        assert_eq!(order.files[0].member.as_deref(), Some("maps"), "{id}");
        assert!(order.deh.is_empty(), "{id}");
    }

    let minutes = recipe(&catalog, "180-minutes-pour-vivre");
    assert_eq!(minutes.components.len(), 2);
    let bonus = &minutes.components[1];
    assert_eq!(bonus.id, "bonus");
    assert!(bonus.optional && !bonus.default);
    assert_eq!(bonus.position, 2);
    let with_bonus = minutes.load_order(&["bonus"]).expect("bonus order");
    assert_eq!(with_bonus.files.len(), 2);
    assert_eq!(with_bonus.files[0].member.as_deref(), Some("maps"));
    assert_eq!(with_bonus.files[1].member.as_deref(), Some("bonus-maps"));
    assert_eq!(with_bonus.files[1].role, Role::Maps);
    assert!(with_bonus.deh.is_empty());

    let hardfest = recipe(&catalog, "hardfest-2");
    let excluded = hardfest
        .progress
        .as_ref()
        .expect("hardfest excludes the dummy and credits maps");
    assert_eq!(excluded.exclude_maps, ["MAP30", "MAP41"]);
    for id in ASSIGNED.iter().filter(|id| **id != "hardfest-2") {
        assert!(
            recipe(&catalog, id).progress.is_none(),
            "{id} has no progress exclusion"
        );
    }
}

/// Tags stay inside the reviewed vocabulary and cite the Cacowards page used.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], &str); 7] = [
        (
            "180-minutes-pour-vivre",
            &[
                "cacowards",
                "challenging",
                "classics",
                "community-projects",
                "megawad",
            ],
            "cacowards/2020",
        ),
        (
            "hardfest-2",
            &["cacowards", "challenging", "community-projects", "megawad"],
            "cacowards/2023",
        ),
        (
            "community-chest-4",
            &["cacowards", "classics", "community-projects", "megawad"],
            "cacowards/2012",
        ),
        (
            "reverie",
            &["cacowards", "classics", "megawad"],
            "cacowards/2011",
        ),
        (
            "stardate-20x7",
            &["cacowards", "challenging", "classics"],
            "cacowards/2017",
        ),
        (
            "doom-404",
            &["cacowards", "classics", "gimmick", "megawad"],
            "cacowards/2018",
        ),
        (
            "interception",
            &["cacowards", "classics", "community-projects", "megawad"],
            "cacowards/2013",
        ),
    ];

    for (id, expected, citation) in cases {
        let recipe = recipe(&catalog, id);
        let mut tags = recipe.tags.clone();
        tags.sort_unstable();
        assert_eq!(
            tags.iter().map(String::as_str).collect::<Vec<_>>(),
            expected,
            "{id} tags"
        );
        assert!(
            recipe.verification.notes.contains(citation),
            "{id} cites {citation}"
        );
        for tag in &recipe.tags {
            assert!(catalog.tags.get(tag).is_some(), "{id} tag {tag}");
        }
    }

    let doom404 = recipe(&catalog, "doom-404");
    assert!(
        doom404
            .verification
            .notes
            .to_ascii_lowercase()
            .contains("404 lines"),
        "doom-404 records the line-count constraint"
    );
}

/// Root and component descriptions stay in plain English.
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
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        let mut copy = vec![recipe.description.as_str()];
        copy.extend(
            recipe
                .components
                .iter()
                .map(|component| component.description.as_str()),
        );
        for text in copy {
            assert!(!text.trim().is_empty(), "{id}");
            let lower = text.to_ascii_lowercase();
            for term in banned {
                assert!(
                    !lower.contains(term),
                    "{id} product copy leaks `{term}`: {text}"
                );
            }
        }
        let evidence = recipe.verification.notes.to_ascii_lowercase();
        assert!(
            evidence.contains("complevel")
                || evidence.contains("dehacked")
                || evidence.contains("umapinfo")
                || evidence.contains("mapinfo"),
            "{id} keeps the technical evidence in verification"
        );
    }
}
