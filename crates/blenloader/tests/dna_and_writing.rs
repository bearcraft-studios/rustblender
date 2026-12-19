// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The generated DNA structs against the original's files: the SDNA our `makesdna` port makes
//! from the headers equals the one the original writes, blocks read as typed structs (in place
//! or rebuilt from older layouts) agree with reads by name, and writing a file again gives the
//! original's bytes.

#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use blenloader::writefile::{self, file_blocks, write_blocks};
use blenloader::{BlendFile, Compare, upgrade};
use std::borrow::Cow;
use std::io::Read;
use std::path::PathBuf;

const VERSIONS: [&str; 7] = ["v280", "v293", "v306", "v402", "v405", "v500", "v503"];

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../tests/data/{tag}_scene.blend"))
}

/// The first difference between two SDNAs, by struct.
fn sdna_difference(ours: &makesdna::Sdna, theirs: &makesdna::Sdna) -> String {
    if ours.structs.len() != theirs.structs.len() {
        let names: Vec<_> = ours.structs.iter().map(|s| s.name.as_str()).collect();
        let missing: Vec<_> =
            theirs.structs.iter().map(|s| s.name.as_str()).filter(|n| !names.contains(n)).take(10).collect();
        let theirs_names: Vec<_> = theirs.structs.iter().map(|s| s.name.as_str()).collect();
        let extra: Vec<_> = names.iter().filter(|n| !theirs_names.contains(n)).take(10).collect();
        return format!(
            "{} structs vs {}; missing {missing:?}; extra {extra:?}",
            ours.structs.len(),
            theirs.structs.len()
        );
    }
    for (i, (a, b)) in ours.structs.iter().zip(&theirs.structs).enumerate() {
        if a.name != b.name || a.size != b.size || a.members.len() != b.members.len() {
            return format!(
                "struct {i}: ours {} ({} bytes, {} members), theirs {} ({} bytes, {} members)",
                a.name,
                a.size,
                a.members.len(),
                b.name,
                b.size,
                b.members.len()
            );
        }
        for (ma, mb) in a.members.iter().zip(&b.members) {
            let (ta, tb) = (ours.type_name(ma.type_index), theirs.type_name(mb.type_index));
            if ma.full_name != mb.full_name || ta != tb {
                return format!("struct {}: ours `{ta} {}`, theirs `{tb} {}`", a.name, ma.full_name, mb.full_name);
            }
        }
    }
    if ours.types != theirs.types {
        let i = ours.types.iter().zip(&theirs.types).position(|(a, b)| a != b).unwrap_or(0);
        return format!(
            "type {i}: ours {:?}, theirs {:?} ({} vs {} types)",
            ours.types.get(i),
            theirs.types.get(i),
            ours.types.len(),
            theirs.types.len()
        );
    }
    if ours.type_sizes != theirs.type_sizes {
        let i = ours.type_sizes.iter().zip(&theirs.type_sizes).position(|(a, b)| a != b).unwrap_or(0);
        return format!(
            "size of type {:?}: ours {:?}, theirs {:?}",
            ours.types.get(i),
            ours.type_sizes.get(i),
            theirs.type_sizes.get(i)
        );
    }
    "same structs and types; member name order differs".to_owned()
}

/// Our `makesdna` port, run over the original's DNA headers, makes byte for byte the SDNA the
/// original 5.3.1 writes into its files.
#[test]
fn generated_sdna_equals_the_originals() {
    let f = BlendFile::open(path("v503")).unwrap();
    let theirs = f.sdna_bytes();
    let ours = dna::SDNA;
    if ours != theirs {
        let detail = match makesdna::Sdna::parse(ours, 8) {
            Ok(o) => sdna_difference(&o, &f.sdna),
            Err(e) => format!("ours does not decode: {e}"),
        };
        let at = ours.iter().zip(theirs).position(|(a, b)| a != b).unwrap_or(ours.len().min(theirs.len()));
        panic!("SDNA differs: {} bytes vs {}, first at byte {at}: {detail}", ours.len(), theirs.len());
    }
    assert_eq!(dna::STRUCT_NAMES.len() + 1, f.sdna.structs.len());
}

/// Blocks read as typed structs agree with reads through the file's own SDNA by name, in every
/// version: in place for the current version, rebuilt member by member for older ones.
#[test]
fn typed_reads_match_named_reads_in_every_version() {
    for tag in VERSIONS {
        let f = BlendFile::open(path(tag)).unwrap();
        let mut objects = 0;
        for ob in f.ids(*b"OB") {
            let t: dna::Object = ob.typed_first().unwrap_or_else(|| panic!("{tag}: object not typed"));
            let s = ob.first().unwrap();
            let name = s.sub("id").unwrap().string("name").unwrap().to_string();
            assert_eq!(dna::str_of(&t.id.name), name, "{tag}");
            assert_eq!(t.loc, s.floats::<3>("loc").unwrap(), "{tag} {name} loc");
            assert_eq!(t.rot, s.floats::<3>("rot").unwrap(), "{tag} {name} rot");
            assert_eq!(t.scale, s.floats::<3>("size").unwrap(), "{tag} {name} scale");
            assert_eq!(i64::from(t.rotmode), s.int("rotmode").unwrap(), "{tag} {name} rotmode");
            assert_eq!(t.data.0, s.ptr("data").unwrap(), "{tag} {name} data pointer");
            if tag == "v503" {
                assert!(matches!(ob.typed::<dna::Object>(), Some(Cow::Borrowed(_))), "{tag}: object copied");
            }
            objects += 1;
        }
        assert_eq!(objects, 9, "{tag}");
        for me in f.ids(*b"ME") {
            let t: dna::Mesh = me.typed_first().unwrap_or_else(|| panic!("{tag}: mesh not typed"));
            let s = me.first().unwrap();
            assert_eq!(i64::from(t.verts_num), s.int("totvert").unwrap(), "{tag} verts");
            assert_eq!(i64::from(t.faces_num), s.int("totpoly").unwrap(), "{tag} faces");
        }
        // A block of another struct is not a mesh.
        let ob = f.ids(*b"OB").next().unwrap();
        assert!(ob.typed::<dna::Mesh>().is_none(), "{tag}");
    }
}

/// The original's file, decompressed.
fn original_bytes(tag: &str) -> Vec<u8> {
    let raw = std::fs::read(path(tag)).unwrap();
    if raw.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        zstd::stream::decode_all(raw.as_slice()).unwrap()
    } else if raw.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        flate2::read::MultiGzDecoder::new(raw.as_slice()).read_to_end(&mut out).unwrap();
        out
    } else {
        raw
    }
}

/// The uncompressed sizes of the frames in a seekable zstd file.
fn frame_sizes(raw: &[u8]) -> Vec<u32> {
    let n = raw.len();
    let u32_at = |at: usize| u32::from_le_bytes(raw[at..at + 4].try_into().unwrap());
    if n < 17 || u32_at(n - 4) != 0x8F92_EAB1 {
        return Vec::new();
    }
    let frames = u32_at(n - 9) as usize;
    let entry = if raw[n - 5] & 0x80 != 0 { 12 } else { 8 };
    let start = n - 9 - frames * entry;
    (0..frames).map(|i| u32_at(start + i * entry + 4)).collect()
}

/// Writing an opened file again gives the original's bytes, uncompressed, and the original's
/// frames when compressed.
#[test]
fn rewriting_gives_the_originals_bytes() {
    for tag in VERSIONS {
        let f = BlendFile::open(path(tag)).unwrap();
        let pieces = write_blocks(&f.header, file_blocks(&f, &|_| None));
        let mut plain = Vec::new();
        writefile::encode(&pieces, false, &mut plain).unwrap();
        let original = original_bytes(tag);
        // Everything up to the end block's header, which older versions filled differently.
        let endb = if f.header.format_version == 1 { 32 } else { 24 };
        assert_eq!(plain.len(), original.len(), "{tag}: size");
        let n = plain.len() - endb;
        if plain[..n] != original[..n] {
            let at = plain.iter().zip(&original).position(|(a, b)| a != b).unwrap();
            panic!("{tag}: rewrite differs from byte {at}");
        }
        assert_eq!(&plain[n..n + 4], b"ENDB", "{tag}");
        // Compressed: the frames fall where the original's fall (for the version we port).
        let raw = std::fs::read(path(tag)).unwrap();
        let theirs = frame_sizes(&raw);
        let ours: Vec<u32> = pieces.iter().map(|p| p.len() as u32).collect();
        let mut zstd_out = Vec::new();
        writefile::encode(&pieces, true, &mut zstd_out).unwrap();
        eprintln!(
            "{tag}: {} frames ({} in the original), compressed bytes {}",
            ours.len(),
            theirs.len(),
            if zstd_out == raw { "identical to the original's" } else { "differ from the original's" }
        );
        if tag == "v503" {
            assert_eq!(ours, theirs, "{tag}: frame sizes");
        }
        let back = BlendFile::from_bytes(zstd_out).unwrap();
        assert_eq!(back.blocks().len(), f.blocks().len(), "{tag}");
    }
}

/// Old files in the current DNA: every struct rebuilt, read back with nothing left to convert.
#[test]
fn upgraded_files_read_back_in_the_current_dna() {
    for tag in VERSIONS {
        let f = BlendFile::open(path(tag)).unwrap();
        let (blocks, stats) = upgrade::upgraded_blocks(&f).unwrap();
        let pieces = write_blocks(&upgrade::current_header(), blocks);
        let mut out = Vec::new();
        writefile::encode(&pieces, false, &mut out).unwrap();
        let g = BlendFile::from_bytes(out).unwrap();
        assert_eq!((g.header.version, g.subversion()), (503, 31), "{tag}");
        assert_eq!(g.sdna_bytes(), dna::SDNA, "{tag}");
        let plan = g.reconstruct().unwrap();
        assert!(plan.compare.iter().all(|c| *c == Compare::Equal), "{tag}: a struct still differs");
        for (a, b) in f.ids(*b"OB").zip(g.ids(*b"OB")) {
            let (a, b) = (a.typed_first::<dna::Object>().unwrap(), b.typed_first::<dna::Object>().unwrap());
            assert_eq!(dna::str_of(&a.id.name), dna::str_of(&b.id.name), "{tag}");
            assert_eq!((a.loc, a.rot, a.scale), (b.loc, b.rot, b.scale), "{tag}");
        }
        if tag == "v503" {
            assert_eq!((stats.rebuilt, stats.removed), (0, 0), "{tag}: {stats:?}");
        } else {
            assert!(stats.rebuilt > 0, "{tag}: {stats:?}");
        }
    }
}

/// A change made through a typed struct is written back: the edited object moves, every other
/// block stays byte for byte as it was.
#[test]
fn typed_edits_are_written() {
    let f = BlendFile::open(path("v503")).unwrap();
    let cube =
        f.ids(*b"OB").find(|b| dna::str_of(&b.typed_first::<dna::Object>().unwrap().id.name) == "OBCube").unwrap();
    let mut ob: dna::Object = cube.typed_first().unwrap();
    ob.loc = [1.5, -2.0, 3.25];
    let edited = bytemuck::bytes_of(&ob).to_vec();
    let index = cube.index;
    let pieces = write_blocks(&f.header, file_blocks(&f, &|i| (i == index).then(|| edited.clone())));
    let mut out = Vec::new();
    writefile::encode(&pieces, true, &mut out).unwrap();
    let g = BlendFile::from_bytes(out).unwrap();
    assert_eq!(g.blocks().len(), f.blocks().len());
    for i in 0..f.blocks().len() as u32 {
        let (a, b) = (f.block(i).unwrap(), g.block(i).unwrap());
        if i == index {
            assert_eq!(b.typed_first::<dna::Object>().unwrap().loc, [1.5, -2.0, 3.25]);
        } else {
            assert_eq!(a.data(), b.data(), "block {i}");
        }
    }
}

/// A mesh's name, its attributes in `AttributeStorage` as sorted `(domain, name, type)`, and the
/// number of generic layers still in its four `CustomData`.
type MeshAttributes = (String, Vec<(i8, String, i16)>, usize);

fn mesh_attributes(f: &BlendFile) -> Vec<MeshAttributes> {
    let mut out = Vec::new();
    for me in f.ids(*b"ME") {
        let m: dna::Mesh = me.typed_first().unwrap();
        let scope = me.index;
        let mut attrs = Vec::new();
        if let Some(b) = f.resolve(scope, m.attribute_storage.dna_attributes.0) {
            for a in b.typed::<dna::Attribute>().unwrap().iter() {
                let name = f.resolve(scope, a.name.0).map(|n| dna::str_of(n.data()).into_owned()).unwrap_or_default();
                attrs.push((a.domain, name, a.data_type));
            }
        }
        attrs.sort();
        let mut generic_layers = 0;
        for cd in [m.vert_data, m.edge_data, m.face_data, m.corner_data] {
            if let Some(b) = f.resolve(scope, cd.layers.0) {
                let layers = b.typed::<dna::CustomDataLayer>().unwrap();
                generic_layers += layers
                    .iter()
                    .take(cd.totlayer as usize)
                    .filter(|l| matches!(l.r#type, 10 | 11 | 12 | 17 | 20 | 22 | 24 | 45..=50 | 52))
                    .count();
            }
        }
        out.push((me.id_name(), attrs, generic_layers));
    }
    out.sort();
    out
}

/// The same scene saved by 5.0 and 5.3: after our upgrade and the ported versioning, the 5.0
/// file's meshes hold the same attributes as the original 5.3.1 wrote, and its scenes the values
/// the ported steps set.
#[test]
fn versioning_5_0_meets_the_originals_5_3() {
    use blenloader::bmain::Main;
    let old = BlendFile::open(path("v500")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    blenloader::versioning::read_legacy_data(&mut main);
    blenloader::versioning::do_versions(&mut main);
    let pieces = write_blocks(&upgrade::current_header(), main.into_blocks());
    let mut out = Vec::new();
    writefile::encode(&pieces, false, &mut out).unwrap();
    let ours = BlendFile::from_bytes(out).unwrap();
    let theirs = BlendFile::open(path("v503")).unwrap();
    let (a, b) = (mesh_attributes(&ours), mesh_attributes(&theirs));
    assert!(a.iter().all(|(_, _, generic)| *generic == 0), "generic layers left in CustomData: {a:?}");
    assert_eq!(a, b, "mesh attributes");
    let scene = |f: &BlendFile| f.ids(*b"SC").next().unwrap().typed_first::<dna::Scene>().unwrap();
    let (s, t) = (scene(&ours), scene(&theirs));
    assert_eq!(s.r.mode & (1 << 28), t.r.mode & (1 << 28), "R_SAVE_OUTPUT");
    assert_eq!(s.r.scemode & (1 << 22), t.r.scemode & (1 << 22), "R_USE_TEXTURE_CACHE");
    assert_eq!(s.r.anisotropic_filter, t.r.anisotropic_filter);
    assert_eq!(s.eevee.direct_light_intensity, t.eevee.direct_light_intensity);
}

/// A 2.80 file's socket default values were raw buffers; read as the original reads files before
/// 3.0, each becomes its socket kind's current struct, big enough for a typed read (the
/// original refuses a current file whose block is smaller: "unexpected data size").
#[test]
fn legacy_socket_values_become_typed() {
    use blenloader::bmain::Main;
    use dna::DnaStruct;
    let old = BlendFile::open(path("v280")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    let raw_before = socket_values(&main).iter().filter(|(_, sdna, _)| *sdna == 0).count();
    blenloader::versioning::read_legacy_data(&mut main);
    let after = socket_values(&main);
    assert!(raw_before > 10, "{raw_before} raw socket values in the 2.80 file");
    let sizes = [
        (0, dna::bNodeSocketValueFloat::SDNA_INDEX as u32, size_of::<dna::bNodeSocketValueFloat>()),
        (1, dna::bNodeSocketValueVector::SDNA_INDEX as u32, size_of::<dna::bNodeSocketValueVector>()),
        (2, dna::bNodeSocketValueRGBA::SDNA_INDEX as u32, size_of::<dna::bNodeSocketValueRGBA>()),
    ];
    for (kind, sdna, len) in &after {
        let want = sizes.iter().find(|(k, _, _)| k == kind);
        if let Some((_, want_sdna, want_len)) = want {
            assert_eq!((sdna, len), (want_sdna, want_len), "socket kind {kind}");
        } else {
            assert_ne!(*sdna, 0, "socket kind {kind} left raw");
        }
    }
    // Values of the kinds that had one then stay; none is left raw.
    let known = [0, 1, 2, 4, 6, 7, 8, 9, 11, 12, 13, 14, 15];
    assert!(after.iter().all(|(kind, _, _)| known.contains(kind)));
    assert!(after.len() > 10);
}

/// (socket kind, DNA struct, length) of every socket default value block among `main`'s blocks.
fn socket_values(main: &blenloader::bmain::Main<'_>) -> Vec<(i16, u32, usize)> {
    use dna::DnaStruct;
    let mut out = Vec::new();
    for b in &main.blocks {
        if b.sdna_index as usize != dna::bNodeSocket::SDNA_INDEX {
            continue;
        }
        for s in b.data.as_chunks::<{ size_of::<dna::bNodeSocket>() }>().0 {
            let s: dna::bNodeSocket = bytemuck::pod_read_unaligned(s);
            if let Some(v) = main.blocks.iter().find(|v| !s.default_value.is_null() && v.old == s.default_value.0) {
                out.push((s.r#type, v.sdna_index, v.data.len()));
            }
        }
    }
    out
}

/// Files before 2.91 tie workspace layouts to windows by the address of the window's hook;
/// versioned, every relation names its window by id (the original drops one without, and its
/// window is left with no layout to show).
#[test]
fn workspace_relations_name_their_windows() {
    use blenloader::bmain::Main;
    use dna::DnaStruct;
    let old = BlendFile::open(path("v280")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    blenloader::versioning::read_legacy_data(&mut main);
    blenloader::versioning::do_versions(&mut main);
    let all = |sdna: usize| -> Vec<Vec<u8>> {
        main.blocks.iter().filter(|b| b.sdna_index as usize == sdna).map(|b| b.data.to_vec()).collect()
    };
    let winids: Vec<i32> = all(dna::wmWindow::SDNA_INDEX)
        .iter()
        .map(|d| bytemuck::pod_read_unaligned::<dna::wmWindow>(&d[..size_of::<dna::wmWindow>()]).winid)
        .collect();
    let relations: Vec<i32> = all(dna::WorkSpaceDataRelation::SDNA_INDEX)
        .iter()
        .map(|d| {
            bytemuck::pod_read_unaligned::<dna::WorkSpaceDataRelation>(&d[..size_of::<dna::WorkSpaceDataRelation>()])
                .parentid
        })
        .collect();
    assert!(!winids.is_empty() && relations.len() >= 5, "{winids:?} {relations:?}");
    assert!(relations.iter().all(|id| winids.contains(id)), "{winids:?} {relations:?}");
}

/// The editor steps reach the editors: screens are stored under the block code `SN` (their ID
/// code is `SR`, under which a search finds none). Every outliner of the 5.0 file scrolls to
/// the active item (5.2.25), no longer expands on focus (5.3.24) and has a sort method (5.3.23),
/// as in the same scene saved by 5.3.1.
#[test]
fn editor_steps_reach_every_screen() {
    use blenloader::bmain::Main;
    use dna::DnaStruct;
    const SCROLL_TO_ACTIVE: i16 = 1 << 7;
    const EXPAND_ON_FOCUS: i16 = 1 << 8;
    let old = BlendFile::open(path("v500")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    let outliners = |main: &Main<'_>| -> Vec<dna::SpaceOutliner> {
        let is = |b: &&writefile::BlockOut<'_>| b.sdna_index as usize == dna::SpaceOutliner::SDNA_INDEX;
        let size = size_of::<dna::SpaceOutliner>();
        main.blocks.iter().filter(is).map(|b| bytemuck::pod_read_unaligned(&b.data[..size])).collect()
    };
    let before = outliners(&main);
    assert!(before.len() >= 5, "{} outliners", before.len());
    assert!(before.iter().any(|s| s.flag & SCROLL_TO_ACTIVE == 0), "the step would have nothing to do");
    blenloader::versioning::do_versions(&mut main);
    for s in outliners(&main) {
        assert_ne!(s.flag & SCROLL_TO_ACTIVE, 0);
        assert_eq!(s.flag & EXPAND_ON_FOCUS, 0);
        assert!(s.sort_method == 1 || s.sort_method == 2, "sort method {}", s.sort_method);
    }
}

/// Images of files before 2.83 have no tiles, which the original needs to read them (it crashes
/// on one without); versioned, each has its primary tile with the image's own settings.
#[test]
fn old_images_get_their_tile() {
    use blenloader::bmain::Main;
    let old = BlendFile::open(path("v280")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    let images = main.ids(*b"IM");
    assert!(!images.is_empty());
    let image = |main: &Main<'_>, i: usize| main.get::<dna::Image>(i, 0).unwrap();
    assert!(images.iter().all(|&i| image(&main, i).tiles.first_.is_null()), "nothing to add");
    blenloader::versioning::do_versions(&mut main);
    for &i in &images {
        let im = image(&main, i);
        let tiles = main.list(i, im.tiles.first_);
        assert_eq!(tiles.len(), 1);
        assert_eq!(im.tiles.first_, im.tiles.last_);
        let tile = main.get::<dna::ImageTile>(tiles[0], 0).unwrap();
        assert_eq!(tile.tile_number, 1001);
        assert_eq!((tile.gen_x, tile.gen_y, tile.gen_type), (im.gen_x, im.gen_y, im.gen_type));
    }
}

/// 4.5 to 5.0: brush sizes become diameters, the scene's unified paint settings (with curves of
/// their own) go to each paint mode, colours become linear, and animation editors get a footer.
#[test]
fn paint_settings_and_regions_of_4_5_files() {
    use blenloader::bmain::Main;
    use dna::DnaStruct;
    let old = BlendFile::open(path("v405")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    let sc = main.ids(*b"SC")[0];
    let tools = |main: &Main<'_>| -> dna::ToolSettings {
        let scene = main.get::<dna::Scene>(sc, 0).unwrap();
        main.get(main.resolve(sc, scene.toolsettings).unwrap(), 0).unwrap()
    };
    let before = tools(&main).unified_paint_settings;
    assert!(before.size > 0);
    blenloader::versioning::do_versions(&mut main);
    let ts = tools(&main);
    assert_eq!(ts.unified_paint_settings.size, before.size * 2);
    let sculpt: dna::Sculpt = main.get(main.resolve(sc, ts.sculpt).unwrap(), 0).unwrap();
    for ups in [sculpt.paint.unified_paint_settings, ts.imapaint.paint.unified_paint_settings] {
        assert_eq!((ups.size, ups.weight), (before.size * 2, before.weight));
        assert_eq!(ups.color, ts.unified_paint_settings.color);
        assert_ne!(ups.curve_rand_hue, ts.unified_paint_settings.curve_rand_hue, "a shared curve");
        assert!(main.resolve(sc, ups.curve_rand_hue).is_some());
    }
    for pal in main.ids(*b"PL") {
        let first = main.get::<dna::Palette>(pal, 0).unwrap().colors.first_;
        for c in main.list(pal, first) {
            let c = main.get::<dna::PaletteColor>(c, 0).unwrap();
            let linear = |x: f32| if x < 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
            assert!(c.rgb.iter().zip(c.color).all(|(&s, l)| (linear(s) - l).abs() < 1e-6), "{:?} {:?}", c.rgb, c.color);
        }
    }
    // The region list of each area whose active editor is an action editor ends well linked.
    let mut editors = 0;
    for sr in main.ids(*b"SN") {
        let screen = main.get::<dna::bScreen>(sr, 0).unwrap();
        for area in main.list(sr, screen.areabase.first_) {
            let a = main.get::<dna::ScrArea>(area, 0).unwrap();
            let Some(space) = main.resolve(sr, a.spacedata.first_) else { continue };
            if main.blocks[space].sdna_index as usize != dna::SpaceAction::SDNA_INDEX {
                continue;
            }
            editors += 1;
            let regions = main.list(sr, a.regionbase.first_);
            let types: Vec<i16> = regions.iter().map(|&r| main.get::<dna::ARegion>(r, 0).unwrap().regiontype).collect();
            assert_eq!(types.iter().filter(|t| **t == 11).count(), 1, "footers in {types:?}");
            assert_eq!(main.blocks[*regions.last().unwrap()].old, a.regionbase.last_.0);
            let mut prev = dna::Ptr::NULL;
            for &r in &regions {
                assert_eq!(main.get::<dna::ARegion>(r, 0).unwrap().prev, prev);
                prev = dna::Ptr(main.blocks[r].old);
            }
        }
    }
    assert!(editors > 0, "no action editor in the file");
}

/// Files before 4.0 keep meshes as arrays of structs. Versioned, every mesh has its geometry as
/// the original reads it: positions, edges, corners and face offsets of their own, with the same
/// values as the old arrays, the flags as attributes in the original's order, and none of the old
/// arrays left.
#[test]
fn old_meshes_keep_their_geometry() {
    use blenloader::bmain::Main;
    for tag in ["v280", "v293", "v306"] {
        let old = BlendFile::open(path(tag)).unwrap();
        let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
        let mut main = Main::new(old.header.version, old.subversion(), blocks);
        // The old arrays, through each layer's data.
        let mut before = Vec::new();
        for me in main.ids(*b"ME") {
            let m = main.get::<dna::Mesh>(me, 0).unwrap();
            let layer = |cd: dna::CustomData, kind: i32| {
                let layers = main.get_all::<dna::CustomDataLayer>(main.resolve(me, cd.layers).unwrap());
                main.resolve(me, layers.iter().find(|l| l.r#type == kind).unwrap().data).unwrap()
            };
            let co: Vec<_> = main.get_all::<dna::MVert>(layer(m.vert_data, 0)).iter().map(|v| v.co_legacy).collect();
            let ev: Vec<_> = main.get_all::<dna::MEdge>(layer(m.edge_data, 3)).iter().map(|e| [e.v1, e.v2]).collect();
            let polys = main.get_all::<dna::MPoly>(layer(m.face_data, 25));
            let loops = main.get_all::<dna::MLoop>(layer(m.corner_data, 26));
            let mut offsets: Vec<i32> = polys.iter().map(|p| p.loopstart).collect();
            offsets.push(m.corners_num);
            let flat: Vec<bool> = polys.iter().map(|p| p.flag_legacy & 1 == 0).collect();
            let corners: (Vec<i32>, Vec<i32>) = loops.iter().map(|l| (l.v, l.e)).unzip();
            before.push((co, ev, offsets, corners, flat));
        }
        assert_eq!(before.len(), 5, "{tag}");
        blenloader::versioning::read_legacy_data(&mut main);
        blenloader::versioning::do_versions(&mut main);
        for (me, (co, ev, offsets, corners, flat)) in main.ids(*b"ME").into_iter().zip(before) {
            let m = main.get::<dna::Mesh>(me, 0).unwrap();
            let attrs = main.get_all::<dna::Attribute>(main.resolve(me, m.attribute_storage.dna_attributes).unwrap());
            let name = |a: &dna::Attribute| dna::str_of(main.data(main.resolve(me, a.name).unwrap())).into_owned();
            let names: Vec<String> = attrs.iter().map(name).collect();
            let data = |n: &str| -> &[u8] {
                let i = names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{tag}: no {n} in {names:?}"));
                let array = main.get::<dna::AttributeArray>(main.resolve(me, attrs[i].data).unwrap(), 0).unwrap();
                main.data(main.resolve(me, array.data).unwrap())
            };
            assert!(!co.is_empty());
            assert_eq!(data("position"), bytemuck::cast_slice::<_, u8>(&co), "{tag}");
            assert_eq!(data(".edge_verts"), bytemuck::cast_slice::<_, u8>(&ev), "{tag}");
            assert_eq!(data(".corner_vert"), bytemuck::cast_slice::<_, u8>(&corners.0), "{tag}");
            assert_eq!(data(".corner_edge"), bytemuck::cast_slice::<_, u8>(&corners.1), "{tag}");
            let face_offsets = main.data(main.resolve(me, m.face_offset_indices).unwrap());
            assert_eq!(face_offsets, bytemuck::cast_slice::<_, u8>(&offsets), "{tag}");
            if flat.contains(&true) {
                assert!(data("sharp_face").iter().zip(&flat).all(|(&a, &b)| (a != 0) == b), "{tag}");
            } else {
                assert!(!names.iter().any(|n| n == "sharp_face"), "{tag}");
            }
            // The geometry arrays come after the flags and in this order, as in the original.
            let order = ["position", ".edge_verts", ".corner_vert", ".corner_edge"];
            let at: Vec<usize> = order.iter().map(|n| names.iter().position(|x| x == n).unwrap()).collect();
            assert!(at.is_sorted(), "{tag}: {names:?}");
            for cd in [m.vert_data, m.edge_data, m.face_data, m.corner_data] {
                let left = main.resolve(me, cd.layers).map(|b| main.get_all::<dna::CustomDataLayer>(b));
                let left: Vec<i32> = left.unwrap_or_default().iter().map(|l| l.r#type).collect();
                assert!(!left.iter().any(|t| [0, 3, 16, 25, 26].contains(t)), "{tag}: old layers left {left:?}");
            }
        }
    }
}

/// 3.6 to 5.3, the brushes and 3D views: scene-sized grease pencil brushes that draw strokes, one
/// input sample, no zero tip scale, and an asset shelf with its header after the tool header.
#[test]
fn brushes_and_asset_shelves_of_3_6_files() {
    use blenloader::bmain::Main;
    use dna::DnaStruct;
    let old = BlendFile::open(path("v306")).unwrap();
    let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
    let mut main = Main::new(old.header.version, old.subversion(), blocks);
    let sizes: Vec<i32> = main.ids(*b"BR").iter().map(|&b| main.get::<dna::Brush>(b, 0).unwrap().size).collect();
    blenloader::versioning::do_versions(&mut main);
    let mut grease = 0;
    for (br, old_size) in main.ids(*b"BR").into_iter().zip(sizes) {
        let b = main.get::<dna::Brush>(br, 0).unwrap();
        assert_eq!(b.size, old_size * 2, "a diameter now");
        assert_eq!(b.input_samples, 1);
        assert!(b.tip_scale_x != 0.0);
        let Some(gs) = main.resolve(br, b.gpencil_settings) else { continue };
        let g = main.get::<dna::BrushGpencilSettings>(gs, 0).unwrap();
        grease += 1;
        assert_ne!(b.flag & (1 << 20), 0, "sized in scene units");
        assert_eq!(b.unprojected_size, old_size as f32 * (1.0 / 2000.0) * 2.0);
        assert_eq!(b.alpha, g.draw_strength);
        assert_ne!(g.flag2 & (1 << 12 | 1 << 13), 0, "draws neither strokes nor fills");
    }
    assert!(grease > 10, "{grease} grease pencil brushes");
    let mut views = 0;
    for sr in main.ids(*b"SN") {
        let screen = main.get::<dna::bScreen>(sr, 0).unwrap();
        for area in main.list(sr, screen.areabase.first_) {
            let a = main.get::<dna::ScrArea>(area, 0).unwrap();
            let Some(space) = main.resolve(sr, a.spacedata.first_) else { continue };
            if main.blocks[space].sdna_index as usize != dna::View3D::SDNA_INDEX {
                continue;
            }
            views += 1;
            let region = |r: usize| main.get::<dna::ARegion>(r, 0).unwrap();
            let regions: Vec<_> = main.list(sr, a.regionbase.first_).into_iter().map(region).collect();
            let at = |kind: i16| regions.iter().position(|r| r.regiontype == kind).unwrap();
            assert_eq!((at(14), at(15)), (at(12) + 1, at(12) + 2), "shelf and header after the tool header");
            // Hidden until used; the header goes with it, no longer split off.
            assert_ne!(regions[at(14)].flag & 1, 0);
            assert_eq!(regions[at(15)].alignment, 2 | 1 << 7);
        }
    }
    assert!(views > 0);
}
