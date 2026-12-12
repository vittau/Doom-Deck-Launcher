//! Spec 120 worker A: offline identity tests for the curated mapset recipes.
//!
//! The assigned `combos/hr.zip` is not Hell Revealed. The recipe `hell-revealed`
//! is `themes/hr/hr.zip`, the megawad the coordinator assigned after that
//! collision. Revolution! (`tvr.zip`) is not embedded: the archive uses implode
//! and the WAD is unfinished. `32in24-14` is the alternate. See
//! `docs/research/reference-120-a.md`.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! for that research file. The tests only read the embedded catalog and never
//! touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, ReleaseDate, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "32in24-14",
    "eternal-doom",
    "hell-revealed",
    "hell-revealed-2",
    "icarus-alien-vanguard",
    "kama-sutra",
    "requiem",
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

/// A kept recipe loads from the embedded catalog once, with no skipped entry.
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
            id: "hell-revealed-2",
            package_size: 2_552_449,
            package_sha256: "df1ae9f86f339403c6b472b767e02610312727632c02de273cf722e2e62022d2",
            idgames_path: "themes/hr/hr2final.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/themes/hr/hr2final.zip",
                "https://mirrors.lug.mtu.edu/idgames/themes/hr/hr2final.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/themes/hr/hr2final.zip",
            ],
            members: &[
                (
                    "maps",
                    "hr2final.wad",
                    6_588_096,
                    "e0ef0403d3f7eedbd4ac0ab97b2d3086920805140db4f7b18a3a398fa91ab1a3",
                    false,
                ),
                (
                    "credits",
                    "hr2final.txt",
                    2_461,
                    "edfa33c286810f9dbe9a3336d26688b8c9fd5ae825ebceee952f899d339ce3ef",
                    true,
                ),
            ],
        },
        Expected {
            id: "kama-sutra",
            package_size: 5_033_142,
            package_sha256: "d4dd21e41633f497bdb1cf4ec6ed8c96d1065ce30430b96a57f7914f1506ee65",
            idgames_path: "levels/doom2/megawads/ksutra.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/ksutra.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/ksutra.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/ksutra.zip",
            ],
            members: &[
                (
                    "maps",
                    "ksutra.wad",
                    15_954_937,
                    "beec7878a91a18eaa3c9d6ea9d6c01440cd355e37bbb1ccbd16f0033609812c0",
                    false,
                ),
                (
                    "credits",
                    "ksutra.txt",
                    18_631,
                    "59c37e7c2d03250ad5e6d00459ec320199a53075dff4a82ae99cc1151263ca4f",
                    true,
                ),
            ],
        },
        Expected {
            id: "icarus-alien-vanguard",
            package_size: 2_849_657,
            package_sha256: "446c5aac35fecbe791f1fc58c3c6f7507ec25ae2114e105af0c78da155095fee",
            idgames_path: "themes/TeamTNT/icarus/icarus.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/themes/TeamTNT/icarus/icarus.zip",
                "https://mirrors.lug.mtu.edu/idgames/themes/TeamTNT/icarus/icarus.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/themes/TeamTNT/icarus/icarus.zip",
            ],
            members: &[
                (
                    "maps",
                    "ICARUS.WAD",
                    8_397_168,
                    "53421c85128c70d90aedc36d8695fe7894d8c81ad8fd08e918cf782cd5edab43",
                    false,
                ),
                (
                    "credits",
                    "ICARUS.TXT",
                    7_519,
                    "0b7eacca7daa081f46c36b1afa2985e436cba89dd463821d7e0928e6129e87f7",
                    true,
                ),
            ],
        },
        Expected {
            id: "eternal-doom",
            package_size: 9_465_652,
            package_sha256: "aa71d0be4ffb6676214c27c92f213925f1ea5ca11fbb4a379672ba8ca6c84854",
            idgames_path: "themes/TeamTNT/eternal/eternal.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/themes/TeamTNT/eternal/eternal.zip",
                "https://mirrors.lug.mtu.edu/idgames/themes/TeamTNT/eternal/eternal.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/themes/TeamTNT/eternal/eternal.zip",
            ],
            members: &[
                (
                    "maps",
                    "ETERNALL.WAD",
                    25_855_356,
                    "ef6d1608e9b74aa74915890206ca5b1dabfb013762f682036b6eda5f4d4151b3",
                    false,
                ),
                (
                    "credits",
                    "ETERNAL.TXT",
                    16_996,
                    "3e87baf00ef21b75b329a0932227ce21c8cd17f657abfc40e509492aba404e0e",
                    true,
                ),
                (
                    "authors",
                    "CREDITS.TXT",
                    2_541,
                    "bf0df0870b9353c9e87ef747348be813eecb79e2c8e7df1a7026d6eeddd33f12",
                    true,
                ),
            ],
        },
        Expected {
            id: "requiem",
            package_size: 3_987_788,
            package_sha256: "36c5e5a6f49203259479c943abc5c9f3369602e101ee9e36d49db59494b36c17",
            idgames_path: "levels/doom2/megawads/requiem.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/requiem.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/requiem.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/requiem.zip",
            ],
            members: &[
                (
                    "maps",
                    "REQUIEM.WAD",
                    11_464_486,
                    "c05dc4b416b17656fbc31358225aa0646ff9a892a5ee785b1fe9afe7e81b2383",
                    false,
                ),
                (
                    "music",
                    "REQMUS.WAD",
                    855_889,
                    "716da6be9f9a1479f8197c6429ecefbea06a26a3d508ad988f37eb9c4a192e03",
                    false,
                ),
                (
                    "credits",
                    "REQUIEM.TXT",
                    27_324,
                    "91fb3b15893d857256b84c21e8b0187f6e9fd44f36eec9050c8a2957dfad5a15",
                    true,
                ),
            ],
        },
        Expected {
            id: "hell-revealed",
            package_size: 2_322_399,
            package_sha256: "0b353a4ba6f5fb5bb06d1484e737fbf7422bbc5894d8a648921844c4042583b3",
            idgames_path: "themes/hr/hr.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/themes/hr/hr.zip",
                "https://mirrors.lug.mtu.edu/idgames/themes/hr/hr.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/themes/hr/hr.zip",
            ],
            members: &[
                (
                    "maps",
                    "HR.WAD",
                    7_027_154,
                    "cab1b83c53c053077a30af8855f55c15621e95910c3e8fa6f02c178c3553661f",
                    false,
                ),
                (
                    "music",
                    "HRMUS.WAD",
                    519_357,
                    "7e325aac8b3de0e2b333ba9966fb670b2139a6d48fa9b6df91eca2bf59d3d420",
                    false,
                ),
                (
                    "credits",
                    "HR.TXT",
                    2_551,
                    "2d7c36d0b5a6a74bb3b6f31e18c9e3940b3eb31ef35b83b876bfa3559f3b7d7c",
                    true,
                ),
            ],
        },
        Expected {
            id: "32in24-14",
            package_size: 14_169_778,
            package_sha256: "5be5d47e87048a751c976a55be1ce68400ff8a9de9e4a9ad071e3d361cf8c962",
            idgames_path: "levels/doom2/Ports/megawads/32in2414.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/32in2414.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/32in2414.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/32in2414.zip",
            ],
            members: &[
                (
                    "maps",
                    "32in24-14.wad",
                    51_086_393,
                    "c1b02cbba17ae268f921fc4823318818c79c24cf226202d2403db684aa098ea8",
                    false,
                ),
                (
                    "credits",
                    "32in24-14.txt",
                    15_550,
                    "ec778eeba8690643aae0e2ab2fd1d2a364cac40a0c1bce5a5c7935a8223f5add",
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
            assert_eq!(member.path, *path, "{} case-exact member path", expected.id);
            assert_eq!(member.size, *size, "{} member size", expected.id);
            assert_eq!(member.sha256, *sha256, "{} member SHA-256", expected.id);
            assert_eq!(member.keep, *keep, "{} keep flag", expected.id);
        }
    }
}

/// R2: base game is Doom II from the release text. Complevel is the vanilla
/// alias (2 on Doom II), except 32in24-14, whose text says Boom-compatible
/// and whose demos are complevel 9. Hell Revealed II and Kama Sutra are
/// limit-removing because the authors say a port is required to save.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        (
            "hell-revealed",
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 1997,
                month: Some(5),
                day: Some(3),
            },
        ),
        (
            "hell-revealed-2",
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 2003,
                month: Some(12),
                day: Some(31),
            },
        ),
        (
            "kama-sutra",
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 2005,
                month: Some(3),
                day: Some(25),
            },
        ),
        (
            "icarus-alien-vanguard",
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 1996,
                month: Some(3),
                day: Some(22),
            },
        ),
        (
            "eternal-doom",
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 1996,
                month: Some(8),
                day: Some(1),
            },
        ),
        (
            "requiem",
            PortFamily::Vanilla,
            ComplevelAlias::Vanilla,
            ReleaseDate {
                year: 1997,
                month: Some(7),
                day: Some(5),
            },
        ),
        (
            "32in24-14",
            PortFamily::Boom,
            ComplevelAlias::Boom,
            ReleaseDate {
                year: 2015,
                month: Some(1),
                day: Some(18),
            },
        ),
    ];

    for (id, family, alias, released) in cases {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.base_game.game, Game::Doom2, "{id} base game");
        assert!(recipe.base_game.variants.is_empty(), "{id}");
        assert_eq!(recipe.compatibility.family, family, "{id} port family");
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(alias),
            "{id}"
        );
        let number = match alias {
            ComplevelAlias::Vanilla => 2,
            ComplevelAlias::Boom => 9,
            other => panic!("{id} unexpected alias {other:?}"),
        };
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
        assert_eq!(recipe.original_release, Some(released), "{id}");
        assert_eq!(recipe.compatibility.runtime.pistol_start, None, "{id}");
    }
}

/// R2: one required main component. Requiem and Hell Revealed load the
/// soundtrack after the maps, matching their batch files. The others load a
/// single map WAD. No external DEHACKED file, including 32in24-14, whose patch
/// is embedded in the WAD.
#[test]
fn assigned_recipes_load_author_order() {
    let catalog = Catalog::embedded();
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.components.len(), 1, "{id}");
        let main = &recipe.components[0];
        assert_eq!(main.id, "main");
        assert!(!main.optional && main.default, "{id}");
        assert_eq!(main.position, 1, "{id}");
        let order = recipe
            .load_order(&[])
            .unwrap_or_else(|error| panic!("{id} default order: {error}"));
        assert!(order.deh.is_empty(), "{id}");

        if id == "requiem" || id == "hell-revealed" {
            assert_eq!(main.members.len(), 2, "{id}");
            assert_eq!(main.members[0].role, Role::Maps);
            assert_eq!(main.members[0].member.as_deref(), Some("maps"));
            assert_eq!(main.members[1].role, Role::Music);
            assert_eq!(main.members[1].member.as_deref(), Some("music"));
            assert_eq!(order.files.len(), 2, "{id}");
            assert_eq!(order.files[0].role, Role::Maps);
            assert_eq!(order.files[1].role, Role::Music);
            assert_eq!(order.files[1].member.as_deref(), Some("music"));
        } else {
            assert_eq!(main.members.len(), 1, "{id}");
            assert_eq!(main.members[0].role, Role::Maps);
            assert_eq!(main.members[0].member.as_deref(), Some("maps"));
            assert_eq!(order.files.len(), 1, "{id}");
            assert_eq!(order.files[0].role, Role::Maps);
        }
    }
}

/// R3: tags are the reviewed vocabulary, with a Cacowards year only where earned.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], Option<&str>); 7] = [
        (
            "hell-revealed",
            &["challenging", "classics", "megawad"],
            None,
        ),
        (
            "hell-revealed-2",
            &[
                "cacowards",
                "challenging",
                "classics",
                "community-projects",
                "megawad",
            ],
            Some("cacowards/2004"),
        ),
        (
            "kama-sutra",
            &["cacowards", "challenging", "classics", "megawad"],
            Some("cacowards/2005"),
        ),
        (
            "icarus-alien-vanguard",
            &["classics", "community-projects", "megawad"],
            None,
        ),
        (
            "eternal-doom",
            &["classics", "community-projects", "megawad"],
            None,
        ),
        (
            "requiem",
            &["classics", "community-projects", "megawad"],
            None,
        ),
        (
            "32in24-14",
            &[
                "cacowards",
                "classics",
                "community-projects",
                "gimmick",
                "megawad",
            ],
            Some("cacowards/2015"),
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
            assert!(catalog.tags.get(tag).is_some(), "{id} tag {tag}");
        }
    }

    let classics = [
        ("hell-revealed", "bestwads/1997.php"),
        ("requiem", "bestwads/1997.php"),
        ("eternal-doom", "bestwads/1997.php"),
        ("icarus-alien-vanguard", "bestwads/1996.php"),
    ];
    for (id, page) in classics {
        let recipe = recipe(&catalog, id);
        assert!(
            recipe.tags.iter().any(|tag| tag == "classics"),
            "{id} is tagged classics"
        );
        assert!(
            recipe.verification.notes.contains(page),
            "{id} cites the Top 100 capture ({page})"
        );
        assert!(
            recipe.verification.notes.contains("id_/"),
            "{id} cites a raw id_ capture"
        );
    }
}

/// Product copy stays plain English. Engine, patch and lump words stay in
/// verification, where players do not read them.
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
        ("hell-revealed-2", "dehacked"),
        ("kama-sutra", "limit-removing"),
        ("icarus-alien-vanguard", "vanilla"),
        ("eternal-doom", "vanilla"),
        ("requiem", "vanilla"),
        ("hell-revealed", "vanilla"),
        ("32in24-14", "boom"),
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
