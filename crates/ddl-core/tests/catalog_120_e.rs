//! Spec 120 worker E: offline identity tests for the curated Hadephobia,
//! Simulacrum, Cydonia, Struggle: Antaresian Legacy, Hellbound, Machete and
//! Base Ganymede: Complete recipes.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-e.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "base-ganymede-complete",
    "cydonia",
    "hadephobia",
    "hellbound",
    "machete",
    "simulacrum",
    "struggle-antaresian-legacy",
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
        members: &'static [(&'static str, &'static str, u64, &'static str, bool)],
    }

    let expected = [
        Expected {
            id: "hadephobia",
            package_size: 7_304_646,
            package_sha256: "76a7a1c88e3ef2b784e3e3685ee114a0c200da5e53336931e8f2ee05a2425801",
            idgames_path: "levels/doom2/Ports/megawads/h_phobia.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/h_phobia.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/h_phobia.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/h_phobia.zip",
            ],
            members: &[
                (
                    "maps",
                    "h_phobia.wad",
                    22_222_384,
                    "c6124ada3b551bfc473840c12f46b03552a253255ff6e8dda3d43a998ad239b6",
                    false,
                ),
                (
                    "credits",
                    "h_phobia.txt",
                    4_104,
                    "c7c53c4177f0966200236326427d08e9bd97e8f2f608a7cb78f5d7eb8816e871",
                    true,
                ),
                (
                    "credits-list",
                    "credits.txt",
                    2_579,
                    "92ec626617394c4277a44b6e4154c10e18fd0f10b38cfdd171ba0e1b2c785b00",
                    true,
                ),
            ],
        },
        Expected {
            id: "simulacrum",
            package_size: 40_979_073,
            package_sha256: "f08373e4e18330985c78048e76d112bae8ac1cbab7e20dda34beefb6f36aafe0",
            idgames_path: "levels/doom2/Ports/megawads/simulacrum.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/simulacrum.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/simulacrum.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/simulacrum.zip",
            ],
            members: &[
                (
                    "maps",
                    "Simulacrum.wad",
                    148_177_980,
                    "406b58723a870d8622e9334f24a225b09e89bd43f8f47d8fe702d7e0ee00fa81",
                    false,
                ),
                (
                    "credits",
                    "Simulacrum.txt",
                    3_824,
                    "7f063d326b3caf613fceb225709fe29517d6643151bfb2b55f4bab0d89ae98e4",
                    true,
                ),
            ],
        },
        Expected {
            id: "cydonia",
            package_size: 1_409_566,
            package_sha256: "12c521f4fcb1c5bae6453e2b27dbc8f71144a809cb8c5c97fe43489abeb71ff1",
            idgames_path: "levels/doom2/Ports/megawads/cydonia.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/cydonia.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/cydonia.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/cydonia.zip",
            ],
            members: &[
                (
                    "maps",
                    "Cydonia.wad",
                    4_357_140,
                    "bdfe38c7dcd5f660b0b99d68252ed43f847546c74bebddfae4ffd680d47512f7",
                    false,
                ),
                (
                    "credits",
                    "Cydonia.txt",
                    5_023,
                    "4aa16aa4e9f3001524d72e7da0514c7cae5e1933ea3f859fb9f4776811c4733c",
                    true,
                ),
            ],
        },
        Expected {
            id: "struggle-antaresian-legacy",
            package_size: 20_710_259,
            package_sha256: "a742467fbd6ed4b274acd5902597469ab8c5e4723cfb3e86aa2c8e5fbfe8603a",
            idgames_path: "levels/doom2/Ports/megawads/strg.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/strg.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/strg.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/strg.zip",
            ],
            members: &[
                (
                    "maps",
                    "STRG.wad",
                    61_670_357,
                    "fb69e8af93909dbd0f4ea5d40c7557170b6831c4abd9b1bd0c9284f2ca10c565",
                    false,
                ),
                (
                    "credits",
                    "STRG.txt",
                    17_745,
                    "4d31c3d417c04d47ac929d3819976ffb38d91f6f9a9c28a26b834afa0ca368fc",
                    true,
                ),
            ],
        },
        Expected {
            id: "hellbound",
            package_size: 17_469_632,
            package_sha256: "04484acefb12ee496f662b085660c9f3fad92b519a29bc4a6814de3433d695fd",
            idgames_path: "levels/doom2/Ports/megawads/hellbnd.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/hellbnd.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/hellbnd.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/hellbnd.zip",
            ],
            members: &[
                (
                    "maps",
                    "Hellbnd.wad",
                    59_606_366,
                    "c4732076a797e4b918d062013ea9e5970f1d26a818c88f85eba3e755ed56cfe6",
                    false,
                ),
                (
                    "credits",
                    "Hellbnd.txt",
                    23_888,
                    "7dcd113f76141b76a76b3808fe8673077e01546ecdaffcce89dc97ff71b31c2c",
                    true,
                ),
            ],
        },
        Expected {
            id: "machete",
            package_size: 7_143_009,
            package_sha256: "d7dba584a9f773e0759e6ca815ea5c1fe41548cab85c58c221d8d3cd6dc2147f",
            idgames_path: "levels/doom2/Ports/megawads/machetefinal.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/machetefinal.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/machetefinal.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/machetefinal.zip",
            ],
            members: &[
                (
                    "maps",
                    "macheteFinal.wad",
                    26_072_735,
                    "b063f75a6bc3a3a8a59f015b684b8554ebd829e4ba10f5fa08aeed847f492b3e",
                    false,
                ),
                (
                    "credits",
                    "macheteFinal.txt",
                    8_298,
                    "10aab2a9a7907e1bbc3646b5998bb2972a07bbc199093625709c511a9fde08f3",
                    true,
                ),
            ],
        },
        Expected {
            id: "base-ganymede-complete",
            package_size: 2_157_227,
            package_sha256: "d1c6259cfadb2f26016f14dec868f5a8391a4adcdf300bf218c2ce6c515fbbbc",
            idgames_path: "levels/doom/megawads/bgcomp.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom/megawads/bgcomp.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom/megawads/bgcomp.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom/megawads/bgcomp.zip",
            ],
            members: &[
                (
                    "maps",
                    "BGComp.wad",
                    6_281_097,
                    "2f46a4be96983fe97d2399dd1524fb8d3451379431a58714e119c7d5ec964962",
                    false,
                ),
                (
                    "credits",
                    "BGComp.txt",
                    3_419,
                    "efcb151f7d5235359bf3155c6c48c5370024646553424a020b9176063f42b906",
                    true,
                ),
            ],
        },
    ];

    let catalog = Catalog::embedded();
    for expected in expected {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(recipe.packages.len(), 1, "{}", expected.id);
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
            expected.members.len(),
            "{}",
            expected.id
        );
        for (member, (id, path, size, sha256, keep)) in package.members.iter().zip(expected.members)
        {
            assert_eq!(member.id, *id, "{} member id", expected.id);
            assert_eq!(member.path, *path, "{} case-exact member path", expected.id);
            assert_eq!(member.size, *size, "{} member size", expected.id);
            assert_eq!(member.sha256, *sha256, "{} member SHA-256", expected.id);
            assert_eq!(member.keep, *keep, "{} keep flag", expected.id);
        }
        assert!(
            package
                .members
                .iter()
                .all(|m| !m.path.to_ascii_lowercase().ends_with(".deh")),
            "{} loads DEHACKED only from the WAD's embedded lump",
            expected.id
        );
    }
}

/// The actual base game and complevel come from the release text and lumps,
/// not the /idgames directory. Cydonia is Plutonia. Base Ganymede is Doom.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        (
            "hadephobia",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        (
            "simulacrum",
            Game::Doom2,
            PortFamily::Mbf21,
            ComplevelAlias::Mbf21,
            21,
        ),
        (
            "cydonia",
            Game::Plutonia,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            4,
        ),
        (
            "struggle-antaresian-legacy",
            Game::Doom2,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            2,
        ),
        (
            "hellbound",
            Game::Doom2,
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            2,
        ),
        (
            "machete",
            Game::Doom2,
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        (
            "base-ganymede-complete",
            Game::Doom,
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            3,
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

/// Main is the only component and loads exactly one WAD, in order; an embedded
/// DEHACKED lump is never a separate `dehacked` member.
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

/// Tags are evidence-backed memberships with the cited Cacowards year.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], &str); 7] = [
        (
            "hadephobia",
            &["cacowards", "classics", "community-projects", "megawad"],
            "cacowards/2013",
        ),
        (
            "simulacrum",
            &["cacowards", "challenging", "megawad"],
            "cacowards/2024",
        ),
        ("cydonia", &["cacowards", "classics"], "cacowards/2021"),
        (
            "struggle-antaresian-legacy",
            &["cacowards", "classics", "megawad"],
            "cacowards/2018",
        ),
        (
            "hellbound",
            &["cacowards", "classics", "megawad"],
            "cacowards/2013",
        ),
        ("machete", &["cacowards", "megawad"], "cacowards/2023"),
        (
            "base-ganymede-complete",
            &["cacowards", "classics"],
            "cacowards/2012",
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

/// Product copy stays plain English. Engine, patch and lump details stay in
/// verification, where players do not see them.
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
        ("hadephobia", "dehacked"),
        ("simulacrum", "umapinfo"),
        ("cydonia", "mapinfo"),
        ("struggle-antaresian-legacy", "dehacked"),
        ("hellbound", "dehacked"),
        ("machete", "dehacked"),
        ("base-ganymede-complete", "vanilla"),
    ];

    for id in ASSIGNED {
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

/// Only Machete states that every map was designed for a pistol start.
#[test]
fn only_machete_suggests_pistol_starts() {
    let catalog = Catalog::embedded();
    assert_eq!(
        recipe(&catalog, "machete")
            .compatibility
            .runtime
            .pistol_start,
        Some(true)
    );
    for id in ASSIGNED.iter().filter(|id| **id != "machete") {
        assert_eq!(
            recipe(&catalog, id).compatibility.runtime.pistol_start,
            None,
            "{id} has no author-stated pistol-start default"
        );
    }
}

/// Bundled screenshots (Cydonia from spec 120, the rest from spec 121) belong to
/// their own recipe and carry a credit; recipes without one use the painted fallback.
#[test]
fn bundled_screenshots_are_owned_and_credited() {
    let catalog = Catalog::embedded();
    assert_eq!(
        recipe(&catalog, "cydonia").screenshots[0].asset,
        "cydonia/01.jpg"
    );
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        for shot in &recipe.screenshots {
            assert!(
                shot.asset.starts_with(&format!("{id}/")),
                "{id} screenshot {} belongs to its own directory",
                shot.asset
            );
            assert!(
                !shot.credit.trim().is_empty(),
                "{id} screenshot is credited"
            );
        }
    }
}
