//! Mods add techs and building kinds (ADR 0069), against the user's own ig2.exe (IG2_INSTALL_DIR).

use ig2_formats::text::Lang;
use ig2_formats::Install;
use ig2_rules::Rules;

const MOD: &str = include_str!("mods/fusion/rules.toml");

fn rules() -> Option<Rules> {
    let inst = Install::from_env(Lang::En)?.expect("valid install");
    Some(Rules::from_install(&inst).expect("catalogued exe"))
}

#[test]
fn the_test_mod_adds_a_tech_in_a_free_field_and_a_kind_after_the_originals() {
    let Some(mut r) = rules() else { return };
    let before = r.clone();
    assert_eq!(r.apply_patch(MOD).unwrap(), 12);
    // Category 9's first free field is 8 (tech 136); kind 56 is the first after the originals.
    assert_eq!(r.added_techs.len(), 1);
    let t = &r.added_techs[0];
    assert_eq!((t.index, t.name.as_str(), t.description.len()), (136, "Fusion reactor", 2));
    assert_eq!(r.techs.len(), 193);
    let tech = &r.techs[136];
    assert_eq!((tech.prerequisites, tech.research_cost, tech.price, tech.building), ([135, 0, 0], 40000, 9000, 56));
    assert_eq!(r.buildings.len(), 57);
    let b = &r.buildings[56];
    assert_eq!((b.tech, b.like, b.role(), b.output, b.priority), (136, 55, 55, 400, before.buildings[55].priority));
    assert_eq!(r.building_models[56], before.building_models[55]);
    assert_eq!((r.building_footprints[56], r.scaffold_heights[55]), (before.building_footprints[55], before.scaffold_heights[54]));
    // The raw record: unknown to every race, AI priority 8, the building, the patched fields.
    let raw = &r.tech_defaults[136 * 276..137 * 276];
    assert_eq!((&raw[0x45..0x48], &raw[0xb7..0xba], raw[0xbf], raw[0xc0], raw[39]), (&[0, 1, 1][..], &[0, 8, 8][..], 8, 0, 56));
    assert_eq!(i32::from_le_bytes(raw[52..56].try_into().unwrap()), 40000);
    // A skirmish start never develops it (the free field's start level was 0).
    assert_eq!((before.skirmish_tech_start[136], r.skirmish_tech_start[136]), (0, i32::MAX));
    // Nothing else moved: every other raw record and every original kind.
    let other = |d: &[u8]| [&d[..136 * 276], &d[137 * 276..]].concat();
    assert_eq!(other(&r.tech_defaults), other(&before.tech_defaults));
    assert!(r.buildings[..56].iter().zip(&before.buildings).all(|(a, b)| a.raw() == b.raw()));
}

#[test]
fn a_second_mod_takes_the_next_field_and_can_name_the_first_mods_entries() {
    let Some(mut r) = rules() else { return };
    r.apply_patch(MOD).unwrap();
    let more = "[[techs.new]]\nkey = \"hot_fusion\"\ncategory = 9\nprerequisites = [\"fusion_reactor\"]\n\
                [[buildings.new]]\nkey = \"hot_fusion\"\nlike = 55\ntech = \"hot_fusion\"\n";
    r.apply_patch(more).unwrap();
    assert_eq!((r.added_techs[1].index, r.techs[137].prerequisites[0], r.techs[137].building), (137, 136, 57));
    assert_eq!((r.buildings[57].tech, r.added_buildings[1].kind), (137, 57));
    // Defaults: the category's latest AI priority, the key as the name.
    assert_eq!((r.tech_defaults[137 * 276 + 0xb8], r.added_techs[1].name.as_str()), (8, "hot_fusion"));
}

#[test]
fn bad_entries_name_what_is_wrong_and_change_nothing() {
    let Some(r) = rules() else { return };
    let err = |t: &str| r.clone().apply_patch(t).unwrap_err();
    assert_eq!(err("[[techs.new]]\ncategory = 9\n"), "techs.new[0]: needs a key = \"…\"");
    assert_eq!(err("[[techs.new]]\nkey = \"a\"\ncategory = 13\n"), "techs.new \"a\".category: expected an integer 1..=12");
    assert_eq!(err("[[techs.new]]\nkey = \"a\"\ncategory = 1\n"), "techs.new \"a\": category 1 has no free field");
    assert_eq!(err("[[techs.new]]\nkey = \"a\"\ncategory = 9\nfield = 7\n"), "techs.new \"a\".field: category 9 field 7 is tech 135 (-Mezon plant), not a free one");
    assert_eq!(err("[[techs.new]]\nkey = \"a\"\ncategory = 9\n[[techs.new]]\nkey = \"a\"\ncategory = 9\n"), "techs.new \"a\": the key is used twice");
    assert_eq!(err("[[techs.new]]\nkey = \"a\"\ncategory = 9\nprerequisites = [\"b\"]\n"), "techs.new \"a\".prerequisites[0]: no added tech \"b\"");
    assert!(err("[[techs.new]]\nkey = \"a\"\ncategory = 9\nprise = 1\n").starts_with("techs.new \"a\".prise: unknown field (fields: category,"));
    assert_eq!(err("[[buildings.new]]\nkey = \"b\"\nlike = 30\n"), "buildings.new \"b\".like: kind 30 can't be copied (the defences 28..=43 and the unused kinds can't)");
    assert_eq!(err("[[buildings.new]]\nkey = \"b\"\nlike = 56\n"), "buildings.new \"b\".like: expected an integer 1..=55");
    assert_eq!(err("[[buildings.new]]\nkey = \"b\"\nlike = 55\ntech = 3\n"), "buildings.new \"b\".tech: tech 3 is not a building tech (81..=144, research categories 6..=9)");
    assert_eq!(err("[[buildings.new]]\nkey = \"b\"\nlike = 55\npriority = 7\n"), "buildings.new \"b\": needs priority 0..=6 and max_hp above 0");
    assert_eq!(err("[techs]\nnew = 3\n"), "techs.new: expected [[techs.new]] entries");
    // An id patch can still reach a new entry by its number.
    let mut m = r.clone();
    m.apply_patch(&format!("{MOD}[techs.136]\nprice = 1\n[buildings.56]\nenergy = 5\n")).unwrap();
    assert_eq!((m.techs[136].price, m.buildings[56].energy), (1, 5));
}

const ARMADA: &str = include_str!("mods/armada/rules.toml");

#[test]
fn the_ship_mod_appends_a_hull_a_weapon_and_a_tank_and_fits_its_parts() {
    let Some(mut r) = rules() else { return };
    let before = r.clone();
    r.apply_patch(ARMADA).unwrap();
    // The research entries: first free fields of categories 5, 2, 11 and 4.
    let idx: Vec<usize> = r.added_techs.iter().map(|a| a.index).collect();
    assert_eq!(idx, [71, 32, 174, 62]);
    // Hulls 25 (cruiser) and 26 (tank) follow the originals and play their roles.
    assert_eq!(r.hulls.len(), 27);
    let (h, t) = (&r.hulls[25], &r.hulls[26]);
    assert_eq!((h.like, h.tech, h.id, h.class, r.hull_role(25)), (9, 71, 9, 1, 9));
    assert_eq!((t.like, t.tech, t.id, t.class, r.hull_role(26)), (22, 174, 22, 2, 22));
    assert_eq!((r.tech_role(71), r.tech_role(174), r.tech_role(62), r.tech_role(32)), (9, 148, 61, 20));
    assert_eq!((r.ground_hull_hp[26], r.ground_hull_hp[25]), (90000, before.ground_hull_hp[9]));
    assert_eq!(r.unit_models.transfer[26], before.unit_models.transfer[22]);
    // Weapon 40 is the beam laser's record with the mod's reload and range.
    let w = &r.space_weapons[40];
    let b = &before.space_weapons[3];
    assert_eq!((w.reload, w.range, w.graphic, w.accuracy), (120, 80, b.graphic, b.accuracy));
    assert_eq!(r.added_weapons[0].tech, 32);
    assert_eq!(r.space_weapon_table().len(), 41 * 0x5c);
    // Parts fit wherever their original fits; the tank's tech is no pod.
    let lists = |t: i32| r.pod_types.iter().filter(|p| p.techs.contains(&t)).map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(lists(32), lists(20));
    assert_eq!(lists(62), lists(61));
    assert!(lists(174).is_empty());
    assert_eq!(r.research_screen.models[61], before.research_screen.models[60]);
    // Nothing original moved.
    assert!(r.hulls[..25].iter().zip(&before.hulls).all(|(a, b)| (a.tech, a.like) == (b.tech, 0)));
    assert_eq!(r.space_weapon_table()[..40 * 0x5c], before.space_weapon_table()[..]);
}

#[test]
fn a_pod_type_can_list_more_than_the_originals_16_techs() {
    let Some(mut r) = rules() else { return };
    let pod = |r: &Rules| r.pod_types.iter().find(|p| p.id == 42).unwrap().techs.clone();
    let before = pod(&r);
    // Six torpedoes like the last rocket (tech 69) take the rocket pod past the exe's 16 entries.
    let mods: String = (0..6).map(|i| format!("[[techs.new]]
key = \"t{i}\"
category = 5
like = 69
")).collect();
    r.apply_patch(&mods).unwrap();
    let after = pod(&r);
    assert_eq!(after.len(), before.len() + 6);
    assert!(after.len() > 16);
    assert_eq!(after[..before.len()], before[..]);
}

#[test]
fn an_added_hull_has_its_own_slots_and_a_mod_can_set_them() {
    let Some(mut r) = rules() else { return };
    let before = r.clone();
    let tech = "[[techs.new]]
key = \"md\"
category = 5
[[techs.new]]
key = \"d2\"
category = 5
";
    // The Destroyer (hull 5) without its lasers: hyperdrive, radar and two rocket slots of one launcher each.
    r.apply_patch(&format!("{tech}[[hulls.new]]
key = \"md\"
like = 5
slots = [[1, 1], [31, 1], [35, 1], [35, 1]]
[[hulls.new]]
key = \"d2\"
like = 5
")).unwrap();
    for race in 1..=8 {
        let slots: Vec<(i32, i32)> = r.hull_slots(race, 25).iter().map(|s| (s.pod_type, s.max_count)).collect();
        assert_eq!(slots[..5], [(1, 1), (31, 1), (35, 1), (35, 1), (0, 0)]);
        // Without slots, a copy of the original's for the race; nothing original moved.
        assert_eq!(r.hull_slots(race, 26), before.hull_slots(race, 5));
        assert_eq!(r.hull_slots(race, 5), before.hull_slots(race, 5));
    }
    let err = |t: &str| before.clone().apply_patch(&format!("{tech}[[hulls.new]]
key = \"x\"
like = 5
tech = \"md\"
{t}")).unwrap_err();
    assert_eq!(err("slots = []
"), "hulls.new \"x\".slots: expected 1 to 12 slots: [[pod type, how many], …]");
    assert_eq!(err("slots = [[2]]
"), "hulls.new \"x\".slots: slot 1: expected [pod type, how many]");
    assert_eq!(err("slots = [[1, 1], [4, 1]]
"), "hulls.new \"x\".slots: slot 2: no pod type 4");
    assert_eq!(err("slots = [[1, 0]]
"), "hulls.new \"x\".slots: slot 1: expected an integer 1..=255");
}

#[test]
fn bad_items_name_what_is_wrong() {
    let Some(r) = rules() else { return };
    let err = |t: &str| r.clone().apply_patch(t).unwrap_err();
    let tech = "[[techs.new]]\nkey = \"a\"\ncategory = 5\n";
    assert_eq!(err("[[hulls.new]]\nkey = \"a\"\nlike = 24\n"), "hulls.new \"a\".like: hull 24 is unused");
    assert_eq!(err("[[hulls.new]]\nkey = \"a\"\nlike = 9\n"), "hulls.new \"a\": needs tech = <an added tech>");
    assert_eq!(err("[[hulls.new]]\nkey = \"a\"\nlike = 9\ntech = 9\n"), "hulls.new \"a\".tech: tech 9 is not a mod's tech");
    assert_eq!(err(&format!("{tech}[[hulls.new]]\nkey = \"a\"\nlike = 9\n[[hulls.new]]\nkey = \"b\"\nlike = 9\ntech = \"a\"\n")), "hulls.new \"b\".tech: tech 71 already is another hull's or weapon's");
    assert_eq!(err(&format!("{tech}[[space_weapons.new]]\nkey = \"a\"\nlike = 30\n")), "space_weapons.new \"a\".tech: weapon 30 has no pod tech: give tech 71 a like");
    assert_eq!(err(&format!("{tech}like = 100\n")), "techs.new \"a\".like: tech 100 is not an original ship or tank item (1..=80, 145..=176)");
    assert!(err(&format!("{tech}[[space_weapons.new]]\nkey = \"a\"\nlike = 3\nrelaod = 1\n")).starts_with("space_weapons.new \"a\".relaod: unknown field (fields: like, tech, sound, kind,"));
}

/// ADR 0091 §2: `icon` and `sound` on new entries, their defaults (the like's) and the sound tables' new records.
#[test]
fn new_entries_bring_their_own_icon_and_sounds() {
    let Some(inst) = Install::from_env(Lang::En) else { return };
    let inst = inst.expect("valid install");
    let mut r = Rules::from_install(&inst).expect("catalogued exe");
    let before = r.clone();
    let looks = MOD.replace("max_hp = 3000", "max_hp = 3000\nicon = \"fusion_prev.xv\"\nsound = \"fusion/start.wav\"");
    let armada = ARMADA.replace("range = 80", "range = 80\nsound = 'fusion\\lance.flac'");
    r.apply_patch(&looks).unwrap();
    r.apply_patch(&armada).unwrap();
    assert_eq!(r.building_models[56].preview, "fusion_prev.xv");
    assert_eq!(r.building_models[56].model, before.building_models[55].model);
    assert_eq!((r.added_buildings[0].sound.as_str(), r.added_weapons[0].sound.as_str(), r.added_weapons[0].like), ("fusion/start.wav", "fusion/lance.flac", 3));
    // Without the fields: the like's picture and sounds, nothing in the tables.
    let mut plain = before.clone();
    plain.apply_patch(MOD).unwrap();
    assert!(plain.added_buildings[0].sound.is_empty());
    assert_eq!(ig2_rules::sounds::building_sound(&plain, 56), None);
    // The sounds follow the exe's records: Colony_Hangok 58, SpWar_Hangok 42.
    let mut t = ig2_rules::sounds::SoundTables::from_exe(&inst.read_raw("ig2.exe").unwrap()).unwrap();
    let n: Vec<usize> = t.tables.iter().map(Vec::len).collect();
    t.add_entry_sounds(&plain);
    assert_eq!(t.tables.iter().map(Vec::len).collect::<Vec<_>>(), n);
    t.add_entry_sounds(&r);
    use ig2_rules::sounds::Table;
    assert_eq!((ig2_rules::sounds::building_sound(&r, 56), ig2_rules::sounds::weapon_sound(&r, 40)), (Some(58), Some(42)));
    assert_eq!((t.get(Table::Colony, 58).unwrap().name.as_str(), t.get(Table::SpWar, 42).unwrap().volume), ("fusion/start.wav", 100));
    // Where the game has no sound or picture of an entry's own, the field is refused.
    let err = |s: &str| before.clone().apply_patch(s).unwrap_err();
    assert!(err(&MOD.replace("ai_priority = 8", "ai_priority = 8\nsound = \"a.wav\"")).contains("a tech has no sound of its own"));
    assert!(err(&ARMADA.replace("range = 80", "range = 80\nmodel = \"x.xv\"")).contains("a new weapon has no model of its own yet"));
    for bad in ["../x.wav", "/x.wav", "c:/x.wav", "x.mp3", "a//b.ogg"] {
        let e = err(&MOD.replace("max_hp = 3000", &format!("max_hp = 3000\nsound = \"{bad}\"")));
        assert!(e.starts_with("buildings.new \"fusion_reactor\".sound: expected a .ogg, .flac or .wav file"), "{bad}: {e}");
    }
}

#[test]
fn ship_items_overflow_a_full_category_into_the_next_ship_category() {
    let Some(mut r) = rules() else { return };
    // Two mods with ten torpedoes in category 5 (6 free fields): the last four take free fields of categories 1..=4.
    let torpedoes = |m: usize, n: usize| (0..n).map(|i| format!("[[techs.new]]\nkey = \"m{m}t{i}\"\ncategory = 5\nlike = 69\n")).collect::<String>();
    r.apply_patch(&torpedoes(0, 6)).unwrap();
    r.apply_patch(&torpedoes(1, 4)).unwrap();
    let cats: Vec<usize> = r.added_techs.iter().map(|a| (a.index - 1) / 16 + 1).collect();
    assert_eq!(cats.iter().filter(|&&c| c == 5).count(), 6);
    assert!(cats.iter().all(|&c| (1..=5).contains(&c)), "{cats:?}");
    // A tech without `like` passes on too when the patch adds a ship part of its key (a hull here).
    let mut h = r.clone();
    h.apply_patch("[[techs.new]]\nkey = \"h\"\ncategory = 5\nprerequisites = [5]\n[[hulls.new]]\nkey = \"h\"\nlike = 5\n").unwrap();
    assert!((1..=4).contains(&((h.added_techs.last().unwrap().index - 1) / 16 + 1)));
    // Otherwise, without `like` a full category stays an error.
    assert_eq!(r.clone().apply_patch("[[techs.new]]\nkey = \"x\"\ncategory = 5\n").unwrap_err(), "techs.new \"x\": category 5 has no free field");
}
