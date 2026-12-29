/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use devkit::IoBuffer;
use devkit::executor::block_on;
use devkit::time::SystemTime;

use super::block::{IMAGES, image};
use super::check::{Tree, check};
use super::disk::{Disk, Image};
use crate::block::{Format, open};
use crate::*;

/// Of `check`, without what a file system of macOS adds.
fn tree(image: &Image) -> Tree {
    check(image, true)
}

/// Lets other programs have the image, too, if they are told where.
fn keep(name: &str, format: Format, image: &Image) {
    if let Ok(folder) = std::env::var("DEVKIT_FS_IMAGES") {
        std::fs::write(Path::new(&folder).join(format!("{name}-{format:?}.img")), image.flat()).unwrap();
    }
}

fn on_each(name: &str, test: impl Fn(&str)) {
    for (format, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let path = format!("/{name}-{format:?}");
        let mount = mount(&path, open(disk.open()).unwrap()).unwrap();
        test(&path);
        mount.unmount().unwrap();
        let image = disk.image();
        tree(&image);
        keep(name, format, &image);
    }
}

fn whole(path: &str) -> Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut out = vec![0; file.metadata()?.len() as usize];
    file.read_exact(&mut out)?;
    assert_eq!(file.read(&mut [0]), Ok(0));
    Ok(out)
}

fn put(path: &str, data: &[u8]) -> Result<()> {
    File::create(path)?.write_all(data)
}

fn noise(seed: usize, len: usize) -> Vec<u8> {
    let mut random = Random(seed as u32 * 2 + 1);
    (0..len).map(|_| random.below(256) as u8).collect()
}

#[derive(Clone)]
struct Random(u32);

impl Random {
    fn below(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % below
    }
}

#[test]
fn files_have_what_was_written() {
    on_each("written", |root| {
        for (i, len) in [0, 1, 511, 512, 513, 4096, 5000, 100_000].into_iter().enumerate() {
            let path = format!("{root}/file {i}.dat");
            put(&path, &noise(i, len)).unwrap();
            assert!(whole(&path).unwrap() == noise(i, len));
        }
        for i in 0..8 {
            let name = format!("{root}/file {i}.dat");
            assert_eq!(whole(&name).unwrap().len(), metadata(&name).unwrap().len() as usize);
        }
        // Over what is there, and past its end.
        let mut expected = noise(7, 100_000);
        let mut file = OpenOptions::new().read(true).write(true).open(&format!("{root}/file 7.dat")).unwrap();
        for (offset, len) in [(10, 5), (500, 9000), (4096, 8192), (99_999, 3000), (110_000, 700)] {
            let data = noise(offset, len);
            assert_eq!(file.write_at(&data, offset as u64), Ok(len));
            expected.resize(expected.len().max(offset + len), 0);
            expected[offset..offset + len].copy_from_slice(&data);
        }
        let mut out = vec![0; expected.len()];
        file.read_exact(&mut out).unwrap();
        assert!(out == expected);
    });
}

#[test]
fn buffers_for_devices_are_written() {
    on_each("io", |root| {
        let mut buffer = IoBuffer::new(50_000).unwrap();
        buffer.copy_from_slice(&noise(1, 50_000));
        let path = format!("{root}/io");
        let mut file = File::create(&path).unwrap();
        let mut expected = Vec::new();
        for range in [0..20_000, 4..16_388, 2..9000, 0..40_960, 7..8] {
            file.write_io(buffer.slice(range.clone())).unwrap();
            expected.extend_from_slice(&buffer[range]);
        }
        assert!(whole(&path).unwrap() == expected);
    });
}

#[test]
fn what_is_in_one_piece_is_written_at_once() {
    let disk = Disk::new(image(Format::ExFat));
    let mount = mount("/once", open(disk.open()).unwrap()).unwrap();
    let mut file = File::create("/once/file").unwrap();
    let buffer = IoBuffer::new(65_536).unwrap();
    disk.writes();
    // The first ones fill the gaps that the image has.
    for _ in 0..40 {
        file.write_io(&buffer).unwrap();
    }
    let writes: Vec<_> = disk.writes().iter().map(|(_, data)| data.len()).collect();
    assert!(writes.contains(&65_536), "{writes:?}");
    mount.unmount().unwrap();
}

#[test]
fn small_writes_are_gathered() {
    for format in [Format::Fat32, Format::ExFat] {
        let disk = Disk::new(image(format));
        let mount = mount("/small", open(disk.open()).unwrap()).unwrap();
        let mut file = File::create("/small/file").unwrap();
        disk.writes();
        for part in noise(3, 20_000).chunks(10) {
            file.write_all(part).unwrap();
        }
        assert!(disk.writes().len() < 60);
        assert!(whole("/small/file").unwrap() == noise(3, 20_000));
        mount.unmount().unwrap();
        tree(&disk.image());
    }
}

#[test]
fn options_say_how_to_open() {
    on_each("options", |root| {
        let path = &format!("{root}/options.txt");
        assert_eq!(OpenOptions::new().write(true).open(path).err(), Some(Error::NotFound));
        for options in [&mut OpenOptions::new(), OpenOptions::new().read(true).create(true), OpenOptions::new().append(true).truncate(true)] {
            assert_eq!(options.open(path).err(), Some(Error::InvalidInput));
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(path).unwrap();
        file.write_all(b"hello").unwrap();
        assert_eq!(file.read(&mut [0]), Err(Error::PermissionDenied));
        assert_eq!(OpenOptions::new().write(true).create_new(true).open(path).err(), Some(Error::AlreadyExists));
        assert_eq!(File::open(path).unwrap().write(b"x"), Err(Error::PermissionDenied));

        let mut end = OpenOptions::new().append(true).open(path).unwrap();
        end.write_all(b" there").unwrap();
        file.write_all(b"!").unwrap();
        end.write_all(b"?").unwrap();
        assert_eq!(whole(path).unwrap(), b"hello!there?");
        OpenOptions::new().write(true).create(true).open(path).unwrap().write_all(b"J").unwrap();
        assert_eq!(whole(path).unwrap(), b"Jello!there?");
        drop(File::create(path).unwrap());
        assert_eq!(whole(path).unwrap(), b"");
        for name in ["a?", "a:b", "dot.", "space ", &"x".repeat(256)] {
            assert_eq!(File::create(&format!("{root}/{name}")).err(), Some(Error::InvalidFilename), "{name}");
        }
        assert_eq!(File::create(&format!("{root}/none/file")).err(), Some(Error::NotFound));
        assert_eq!(File::create(&format!("{root}/dir")).err(), Some(Error::IsADirectory));
        put(&format!("{root}/{}", "長".repeat(255)), b"long").unwrap();
    });
}

#[test]
fn lengths_change() {
    on_each("length", |root| {
        let path = &format!("{root}/length");
        let file = OpenOptions::new().read(true).write(true).create(true).open(path).unwrap();
        let mut expected = Vec::new();
        for (i, len) in [100, 5000, 700, 40_000, 39_999, 0, 1, 20_000, 0].into_iter().enumerate() {
            file.set_len(len as u64).unwrap();
            expected.resize(len, 0);
            assert!(whole(path).unwrap() == expected, "{len}");
            if len > 600 {
                let data = noise(i, 50);
                file.write_at(&data, 600).unwrap();
                expected[600..650].copy_from_slice(&data);
            }
        }
        assert_eq!(metadata(path).unwrap().len(), 0);
    });
}

#[test]
fn open_files_are_the_same_one() {
    on_each("same", |root| {
        let path = &format!("{root}/same");
        let mut writer = File::create(path).unwrap();
        let mut reader = File::open(path).unwrap();
        let mut out = [0; 5];
        writer.write_all(b"first").unwrap();
        reader.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"first");
        assert_eq!(metadata(path).unwrap().len(), 5);
        let listed = read_dir(root).unwrap().map(Result::unwrap).find(|entry| entry.file_name() == "same").unwrap();
        assert_eq!(listed.metadata().len(), 5);

        assert_eq!(remove_file(path), Err(Error::InUse));
        let other = &format!("{root}/other");
        put(other, b"other").unwrap();
        assert_eq!(rename(other, path), Err(Error::InUse));

        // It may move, and is still the same.
        let moved = &format!("{root}/dir/moved to here.txt");
        rename(path, moved).unwrap();
        assert_eq!(File::open(path).err(), Some(Error::NotFound));
        writer.write_all(b"again").unwrap();
        reader.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"again");
        drop((writer, reader));
        assert_eq!(whole(moved).unwrap(), b"firstagain");
        rename(other, moved).unwrap();
        assert_eq!(whole(moved).unwrap(), b"other");
        remove_file(moved).unwrap();
        assert_eq!(whole(moved), Err(Error::NotFound));
    });
}

#[test]
fn directories_come_and_go() {
    on_each("folders", |root| {
        let path = |name: &str| format!("{root}/{name}");
        create_dir(&path("one")).unwrap();
        assert_eq!(create_dir(&path("ONE")), Err(Error::AlreadyExists));
        assert_eq!(create_dir(&path("two/three")), Err(Error::NotFound));
        create_dir_all(&path("one/two/three")).unwrap();
        create_dir_all(&path("one/two/three")).unwrap();
        assert_eq!(create_dir_all(&path("hello.txt/x")), Err(Error::NotADirectory));
        put(&path("one/two/three/file"), b"deep").unwrap();
        assert_eq!(remove_dir(&path("one/two")), Err(Error::DirectoryNotEmpty));
        assert_eq!(remove_dir(&path("hello.txt")), Err(Error::NotADirectory));
        assert_eq!(remove_file(&path("one")), Err(Error::IsADirectory));
        assert_eq!(remove_dir(root), Err(Error::InvalidInput));

        assert_eq!(rename(&path("one"), &path("one/two/one")), Err(Error::InvalidInput));
        rename(&path("one/two"), &path("moved")).unwrap();
        assert_eq!(whole(&path("moved/three/file")).unwrap(), b"deep");
        assert_eq!(rename(&path("moved"), &path("hello.txt")), Err(Error::NotADirectory));
        assert_eq!(rename(&path("hello.txt"), &path("moved")), Err(Error::IsADirectory));
        assert_eq!(rename(&path("one"), &path("moved")), Err(Error::DirectoryNotEmpty));
        rename(&path("moved/three"), &path("one")).unwrap();
        assert_eq!(whole(&path("one/file")).unwrap(), b"deep");
        remove_dir(&path("moved")).unwrap();

        let reader = read_dir(&path("one")).unwrap();
        remove_file(&path("one/file")).unwrap();
        assert_eq!(remove_dir(&path("one")), Err(Error::InUse));
        drop(reader);
        remove_dir(&path("one")).unwrap();
        assert_eq!(read_dir(&path("one")).err(), Some(Error::NotFound));
    });
}

#[test]
fn names_keep_their_case_and_can_change_it() {
    on_each("case", |root| {
        let names = |root: &str| read_dir(root).unwrap().map(|entry| entry.unwrap().file_name().to_owned()).collect::<Vec<_>>();
        create_dir(&format!("{root}/c")).unwrap();
        let dir = &format!("{root}/c");
        put(&format!("{dir}/UPPER.TXT"), b"1").unwrap();
        put(&format!("{dir}/upper.txt"), b"2").unwrap();
        assert_eq!(names(dir), ["UPPER.TXT"]);
        rename(&format!("{dir}/upper.TXT"), &format!("{dir}/Upper.txt")).unwrap();
        assert_eq!(names(dir), ["Upper.txt"]);
        rename(&format!("{dir}/Upper.txt"), &format!("{dir}/Upper.txt")).unwrap();
        put(&format!("{dir}/ÄÖ日本.txt"), b"3").unwrap();
        assert_eq!(whole(&format!("{dir}/äö日本.TXT")).unwrap(), b"3");
        assert_eq!(whole(&format!("{dir}/upper.txt")).unwrap(), b"2");
    });
}

#[test]
fn directories_grow() {
    on_each("many", |root| {
        create_dir(&format!("{root}/grow")).unwrap();
        let path = |i: usize| format!("{root}/grow/a file with a long name, number {i}.txt");
        for i in 0..150 {
            put(&path(i), &noise(i, i)).unwrap();
        }
        for i in (0..150).step_by(3) {
            remove_file(&path(i)).unwrap();
        }
        for i in 150..220 {
            put(&path(i), &noise(i, i)).unwrap();
        }
        assert_eq!(read_dir(&format!("{root}/grow")).unwrap().count(), 170);
        for i in (0..220).filter(|i| *i >= 150 || i % 3 != 0) {
            assert!(whole(&path(i)).unwrap() == noise(i, i));
        }
    });
}

#[test]
fn a_full_volume_stays_whole() {
    for format in [Format::Fat12, Format::ExFat] {
        let disk = Disk::new(image(format));
        let before = tree(&disk.image());
        let mount = mount("/full", open(disk.open()).unwrap()).unwrap();
        put("/full/small", b"small").unwrap();
        let mut file = File::create("/full/large").unwrap();
        let part = noise(1, 100_000);
        let mut parts = 0;
        while file.write_all(&part) == Ok(()) {
            parts += 1;
        }
        assert_eq!(file.write_all(&part), Err(Error::StorageFull));
        assert_eq!(file.metadata().unwrap().len(), parts * 100_000);
        assert!(parts > 5);
        // What did not fit left its room.
        file.write_all(&part[..1024]).unwrap();
        drop(file);
        assert_eq!(whole("/full/large").unwrap().len() as u64, parts * 100_000 + 1024);
        remove_file("/full/large").unwrap();
        put("/full/again", &part).unwrap();
        remove_file("/full/again").unwrap();
        remove_file("/full/small").unwrap();
        mount.unmount().unwrap();
        assert!(tree(&disk.image()) == before);
        keep("full", format, &disk.image());
    }
}

#[test]
fn the_root_of_fat_does_not_grow() {
    let disk = Disk::new(image(Format::Fat12));
    let mount = mount("/fixed", open(disk.open()).unwrap()).unwrap();
    let created = (0..).take_while(|i| File::create(&format!("/fixed/FILE{i}")).is_ok()).count();
    assert!(created > 100);
    assert_eq!(File::create("/fixed/ONEMORE").err(), Some(Error::StorageFull));
    assert_eq!(create_dir("/fixed/ONEMORE").err(), Some(Error::StorageFull));
    mount.unmount().unwrap();
    tree(&disk.image());
}

#[test]
fn a_medium_can_be_read_only() {
    let disk = Disk::with(image(Format::Fat16), true);
    let mount = mount("/fixture", open(disk.open()).unwrap()).unwrap();
    assert_eq!(whole("/fixture/hello.txt").unwrap(), b"Hello, file system\n");
    assert_eq!(File::create("/fixture/new").err(), Some(Error::ReadOnly));
    assert_eq!(OpenOptions::new().append(true).open("/fixture/hello.txt").err(), Some(Error::ReadOnly));
    assert_eq!(remove_file("/fixture/hello.txt"), Err(Error::ReadOnly));
    assert_eq!(create_dir("/fixture/new"), Err(Error::ReadOnly));
    assert_eq!(rename("/fixture/hello.txt", "/fixture/x"), Err(Error::ReadOnly));
    mount.unmount().unwrap();
}

#[test]
fn files_are_not_renamed_across_mounts() {
    let disks = [Disk::new(image(Format::Fat12)), Disk::new(image(Format::Fat16))];
    let mounts = [0, 1].map(|i| mount(&format!("/across{i}"), open(disks[i].open()).unwrap()).unwrap());
    assert_eq!(rename("/across0/hello.txt", "/across1/new"), Err(Error::CrossesDevices));
    for mount in mounts {
        mount.unmount().unwrap();
    }
}

#[test]
fn changes_are_saved_by_themselves() {
    for (format, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let mount = mount("/later", open(disk.open()).unwrap()).unwrap();
        let mut file = File::create("/later/later.txt").unwrap();
        file.write_all(b"later").unwrap();
        file.sync_all().unwrap();
        let synced = check(&disk.image(), false);
        assert_eq!(synced["later.txt"].as_deref(), Some(&b"later"[..]));
        file.write_all(b", more").unwrap();
        drop(file);
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!(tree(&disk.image())["later.txt"].as_deref(), Some(&b"later, more"[..]), "{format:?}");

        // The medium goes before all is saved.
        put("/later/lost.txt", b"lost").unwrap();
        disk.swap();
        assert_eq!(mount.unmount(), Err(Error::Removed));
        check(&disk.image(), false);
        assert!(open(disk.open()).is_ok());
    }
}

#[test]
fn what_could_not_be_written_is_written_later() {
    for (format, packed) in IMAGES {
        let disk = Disk::new(Image::unpack(packed));
        let mount = mount("/failing", open(disk.open()).unwrap()).unwrap();
        let kept = whole("/failing/whole.bin").unwrap();
        let mut file = File::create("/failing/file").unwrap();
        file.write_all(b"before").unwrap();
        disk.fail(true);
        let error = Error::Device(devkit::device::Error::InvalidArgument);
        assert_eq!(file.sync_all(), Err(error));
        assert_eq!(file.write_all(&noise(1, 20_000)), Err(error));
        assert_eq!(remove_file("/failing/whole.bin"), Err(error));
        disk.fail(false);
        file.write_all(b", after").unwrap();
        file.sync_all().unwrap();
        assert_eq!(whole("/failing/file").unwrap(), b"before, after");
        // It failed before the change or while that was saved.
        let found = whole("/failing/whole.bin");
        assert!(found == Err(Error::NotFound) || found.as_ref() == Ok(&kept), "{format:?}");
        mount.unmount().unwrap();
        let saved = tree(&disk.image());
        assert_eq!(saved["file"].as_deref(), Some(&b"before, after"[..]), "{format:?}");
        // `check` has short names in upper case.
        let on_medium = saved.into_iter().find(|(path, _)| path.eq_ignore_ascii_case("whole.bin"));
        assert!(on_medium.and_then(|(_, data)| data) == found.ok(), "{format:?}");
    }
}

#[test]
fn times_are_kept() {
    let time = SystemTime::from_unix(1_800_000_001);
    on_each("times", |root| {
        let path = &format!("{root}/time");
        put(path, b"x").unwrap();
        let unset = metadata(path).unwrap().modified().unwrap();
        assert!(unset == SystemTime::from_unix(315_532_800) || unset > time);
        SystemTime::set(time);
        put(path, b"y").unwrap();
        // As stored, once nothing has it open.
        drop(File::open(path).unwrap());
        let modified = metadata(path).unwrap().modified().unwrap().unix_seconds() - time.unix_seconds();
        assert!((-2..60).contains(&modified), "{modified}");
    });
}

/// Polls `future` up to `polls` times, and then gives up.
fn try_for<T>(future: impl Future<Output = T>, polls: usize) -> Option<T> {
    let mut future = pin!(future);
    (0..polls).find_map(|_| match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    })
}

struct Model {
    root: String,
    tree: Tree,
    random: Random,
}

const NAMES: [&str; 7] = ["A.TXT", "b", "a longer name.txt", "日本語の名前.dat", "c.dir", "Mixed.Case", "D"];

impl Model {
    fn path(&mut self) -> String {
        let dirs: Vec<_> = self.tree.iter().filter(|(_, data)| data.is_none()).map(|(path, _)| path.clone()).collect();
        let name = NAMES[self.random.below(NAMES.len())];
        let index = self.random.below(dirs.len() + 1);
        match dirs.get(index).filter(|dir| dir.matches('/').count() < 2) {
            Some(dir) => format!("{dir}/{name}"),
            None => name.into(),
        }
    }

    fn is_empty(&self, path: &str) -> bool {
        !self.tree.keys().any(|other| below(other, path))
    }

    /// Takes in what is really there, after something was given up. Anything
    /// but `paths` has to be as before.
    fn adopt(&mut self, paths: &[&str]) {
        for path in paths {
            self.tree.retain(|other, _| other != path && !below(other, path));
            self.adopt_all(path);
        }
    }

    fn adopt_all(&mut self, path: &str) {
        let full = format!("{}/{path}", self.root);
        let Ok(found) = metadata(&full) else { return };
        if found.is_file() {
            self.tree.insert(path.into(), Some(whole(&full).unwrap()));
            return;
        }
        self.tree.insert(path.into(), None);
        for entry in read_dir(&full).unwrap().collect::<Vec<_>>() {
            self.adopt_all(&format!("{path}/{}", entry.unwrap().file_name()));
        }
    }

    /// Does something, maybe only in part, and compares the result.
    fn step(&mut self, polls: usize) {
        let path = self.path();
        let full = format!("{}/{path}", self.root);
        let known = self.tree.get(&path).cloned();
        match self.random.below(12) {
            0..5 => {
                let len = [10, 600, 5000, 30_000][self.random.below(4)];
                let data = noise(self.random.below(1000), self.random.clone().below(len) + 1);
                let offset = self.random.below(12_000);
                let kind = self.random.below(4);
                let mut options = OpenOptions::new();
                options.write(true).create(true).append(kind == 0).truncate(kind == 1);
                let result = try_for(
                    async {
                        let mut file = options.open_async(&full).await?;
                        if kind >= 2 { file.write_at_async(&data, offset as u64).await.map(drop) } else { file.write_all_async(&data).await }
                    },
                    polls,
                );
                match (result, known) {
                    (None, _) => self.adopt(&[&path]),
                    (Some(result), Some(None)) => assert_eq!(result, Err(Error::IsADirectory)),
                    (Some(result), known) => {
                        assert_eq!(result, Ok(()));
                        let mut content = known.flatten().unwrap_or_default();
                        if kind == 1 {
                            content.clear();
                        }
                        let offset = [content.len(), 0, offset, offset][kind];
                        content.resize(content.len().max(offset + data.len()), 0);
                        content[offset..offset + data.len()].copy_from_slice(&data);
                        self.tree.insert(path, Some(content));
                    }
                }
            }
            5 => {
                let len = self.random.below(20_000);
                let result = try_for(
                    async { OpenOptions::new().write(true).open_async(&full).await?.set_len_async(len as u64).await },
                    polls,
                );
                match (result, known) {
                    (None, _) => self.adopt(&[&path]),
                    (Some(result), None) => assert_eq!(result, Err(Error::NotFound)),
                    (Some(result), Some(None)) => assert_eq!(result, Err(Error::IsADirectory)),
                    (Some(result), Some(Some(mut content))) => {
                        assert_eq!(result, Ok(()));
                        content.resize(len, 0);
                        self.tree.insert(path, Some(content));
                    }
                }
            }
            6 => match (try_for(create_dir_async(&full), polls), known) {
                (None, _) => self.adopt(&[&path]),
                (Some(result), Some(_)) => assert_eq!(result, Err(Error::AlreadyExists)),
                (Some(result), None) => {
                    assert_eq!(result, Ok(()));
                    self.tree.insert(path, None);
                }
            },
            7 => match (try_for(remove_file_async(&full), polls), known) {
                (None, _) => self.adopt(&[&path]),
                (Some(result), None) => assert_eq!(result, Err(Error::NotFound)),
                (Some(result), Some(None)) => assert_eq!(result, Err(Error::IsADirectory)),
                (Some(result), Some(_)) => {
                    assert_eq!(result, Ok(()));
                    self.tree.remove(&path);
                }
            },
            8 => match (try_for(remove_dir_async(&full), polls), known) {
                (None, _) => self.adopt(&[&path]),
                (Some(result), None) => assert_eq!(result, Err(Error::NotFound)),
                (Some(result), Some(Some(_))) => assert_eq!(result, Err(Error::NotADirectory)),
                (Some(result), Some(None)) if self.is_empty(&path) => {
                    assert_eq!(result, Ok(()));
                    self.tree.remove(&path);
                }
                (Some(result), Some(None)) => assert_eq!(result, Err(Error::DirectoryNotEmpty)),
            },
            9..11 => {
                let to = self.path();
                let result = try_for(rename_async(&full, &format!("{}/{to}", self.root)), polls);
                let target = self.tree.get(&to).cloned();
                let expected = match (&known, &target) {
                    (None, _) => Err(Error::NotFound),
                    _ if path == to => Ok(()),
                    (Some(None), _) if below(&to, &path) => Err(Error::InvalidInput),
                    (Some(None), Some(Some(_))) => Err(Error::NotADirectory),
                    (Some(Some(_)), Some(None)) => Err(Error::IsADirectory),
                    (Some(None), Some(None)) if !self.is_empty(&to) => Err(Error::DirectoryNotEmpty),
                    _ => Ok(()),
                };
                match result {
                    None => {
                        self.adopt(&[&path, &to]);
                        if expected == Ok(()) && known.is_some() {
                            // It is at one of the two, whatever happened.
                            assert!(self.tree.get(&path) == known.as_ref() || self.tree.get(&to) == known.as_ref());
                        }
                    }
                    Some(result) => {
                        assert_eq!(result, expected, "{path} to {to}");
                        if result == Ok(()) && path != to {
                            let moved: Vec<_> = self.tree.extract_if(.., |other, _| *other == path || below(other, &path)).collect();
                            self.tree.extend(moved.into_iter().map(|(other, data)| (format!("{to}{}", &other[path.len()..]), data)));
                        }
                    }
                }
            }
            _ => match known {
                Some(Some(content)) => assert!(whole(&full).unwrap() == content, "{path}"),
                Some(None) => assert!(metadata(&full).unwrap().is_dir()),
                None => assert_eq!(metadata(&full), Err(Error::NotFound)),
            },
        }
    }
}

fn below(path: &str, dir: &str) -> bool {
    path.strip_prefix(dir).is_some_and(|rest| rest.starts_with('/'))
}

fn run_model(name: &str, format: Format, seed: u32, steps: usize, is_cancelled: bool) {
    let disk = Disk::new(image(format));
    let mut original = tree(&disk.image());
    let root = format!("/{name}-{format:?}-{seed}");
    let mut volume = mount(&root, open(disk.open()).unwrap()).unwrap();
    create_dir(&format!("{root}/w")).unwrap();
    if is_cancelled {
        disk.slow_down();
    }
    let mut model = Model { root: format!("{root}/w"), tree: Tree::new(), random: Random(seed * 2 + 1) };
    for step in 0..steps {
        let polls = if is_cancelled && model.random.below(2) == 0 { model.random.below(40) } else { usize::MAX };
        model.step(polls);
        if step % 50 == 49 {
            volume.unmount().unwrap();
            let mut found = tree(&disk.image());
            let own: Tree = found.extract_if(.., |path, _| below(path, "w")).map(|(path, data)| (path[2..].into(), data)).collect();
            assert!(own == model.tree, "after {step} steps from {seed}: {:?} {:?}", own.keys(), model.tree.keys());
            found.remove("w");
            assert!(found == original);
            volume = mount(&root, open(disk.open()).unwrap()).unwrap();
        }
    }
    volume.unmount().unwrap();
    original.clear();
    keep(name, format, &disk.image());
}

#[test]
fn many_operations_do_what_a_model_does() {
    for (format, _) in IMAGES {
        for seed in 1..5 {
            run_model("model", format, seed, 400, false);
        }
    }
}

#[test]
fn operations_can_be_given_up_at_any_time() {
    for (format, _) in IMAGES {
        for seed in 1..7 {
            run_model("given-up", format, seed, 400, true);
        }
    }
}

#[test]
fn files_stay_whole_when_the_power_goes() {
    for (format, _) in IMAGES {
        let disk = Disk::new(image(format));
        let root = &format!("/power-{format:?}");
        let mount = mount(root, open(disk.open()).unwrap()).unwrap();
        let path = |name: &str| format!("{root}/{name}");
        put(&path("replaced.txt"), &noise(1, 3000)).unwrap();
        put(&path("grows.txt"), &noise(2, 3000)).unwrap();
        for i in 0..20 {
            put(&path(&format!("gone {i}")), &noise(i, 2000)).unwrap();
        }
        mount.unmount().unwrap();
        let mut image = disk.image();
        let before = tree(&image);

        let mount = crate::mount(root, open(disk.open()).unwrap()).unwrap();
        disk.writes();
        let mut file = OpenOptions::new().append(true).open(&path("grows.txt")).unwrap();
        create_dir(&path("new")).unwrap();
        for i in 0..20 {
            remove_file(&path(&format!("gone {i}"))).unwrap();
            file.write_all(&noise(i, 1500)).unwrap();
            put(&path(&format!("new/a new file {i}")), &noise(i, 1000)).unwrap();
            if i % 5 == 0 {
                file.sync_all().unwrap();
            }
        }
        put(&path("new/replacement"), &noise(3, 5000)).unwrap();
        rename(&path("new/replacement"), &path("replaced.txt")).unwrap();
        mount.unmount().unwrap();

        for (i, (lba, data)) in disk.writes().into_iter().enumerate() {
            image.write(lba, &data);
            // An item that moves is there twice for a moment, so this cannot
            // tell that from an error.
            let found = std::panic::catch_unwind(|| check(&image, false));
            let Ok(found) = found else {
                assert!(is_moving(&image), "after {i} writes to {format:?}");
                continue;
            };
            for (path, data) in &before {
                match (path.as_str(), data, found.get(path)) {
                    ("replaced.txt", Some(old), Some(Some(now))) => assert!(now == old || *now == noise(3, 5000)),
                    ("grows.txt", Some(old), Some(Some(now))) => assert!(now.starts_with(old)),
                    (name, _, None) if name.starts_with("gone") => {}
                    (_, _, now) => assert!(now == Some(data), "{path} after {i} writes to {format:?}"),
                }
            }
        }
        assert!(tree(&image)["replaced.txt"] == Some(noise(3, 5000)));
    }
}

#[test]
fn files_of_exfat_are_there_while_their_entries_change() {
    let disk = Disk::new(image(Format::ExFat));
    let mount = mount("/entries", open(disk.open()).unwrap()).unwrap();
    create_dir("/entries/d").unwrap();
    let path = |i: usize| format!("d/{i}-{}", "x".repeat(i * 7 % 50));
    let full = |i: usize| format!("/entries/{}", path(i));
    for i in 0..60 {
        put(&full(i), b"old").unwrap();
    }
    for i in (0..60).step_by(4) {
        remove_file(&full(i)).unwrap();
    }
    for i in 60..90 {
        put(&full(i), b"old").unwrap();
    }
    mount.unmount().unwrap();
    let mut image = disk.image();
    let files: Vec<_> = (0..90).filter(|i| *i >= 60 || i % 4 != 0).collect();
    assert_eq!(tree(&image).keys().filter(|path| below(path, "d")).count(), files.len());

    let mount = crate::mount("/entries", open(disk.open()).unwrap()).unwrap();
    disk.writes();
    for i in &files {
        let mut file = OpenOptions::new().append(true).open(&full(*i)).unwrap();
        file.write_all(b", new").unwrap();
        file.sync_all().unwrap();
    }
    mount.unmount().unwrap();
    // The power may go between any two blocks.
    for (lba, data) in disk.writes() {
        for (block, bytes) in (lba..).zip(data.chunks(512)) {
            image.write(block, bytes);
            let found = check(&image, false);
            for i in &files {
                let content = found.get(&path(*i)).cloned().flatten();
                assert!(content.is_some_and(|content| content.starts_with(b"old")), "{} is gone", path(*i));
            }
        }
    }
    keep("entries", Format::ExFat, &image);
}

/// Whether the replaced file and the one that replaces it are both there.
fn is_moving(image: &Image) -> bool {
    let disk = Disk::new(image.clone());
    let volume = open(disk.open()).unwrap();
    let len = |path| block_on(volume.metadata(path)).map(|metadata| metadata.len());
    len("replaced.txt") == Ok(5000) && len("new/replacement") == Ok(5000)
}
