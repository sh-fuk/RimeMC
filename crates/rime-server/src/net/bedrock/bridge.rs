//! Bedrock bridge extras: inventories, containers, item stack requests,
//! item entities, equipment, entity flags, sounds and weather.

use super::*;
use crate::data::{CookKind, Items, Stack};
use crate::game::blockentity::Screen;
use crate::game::inventory::{Inventory, Window};
use std::sync::OnceLock;

const ADD_ITEM_ENTITY: u32 = 0x0f;
const TAKE_ITEM_ENTITY: u32 = 0x11;
const LEVEL_EVENT: u32 = 0x19;
const ENTITY_EVENT: u32 = 0x1b;
const MOB_ARMOR_EQUIPMENT: u32 = 0x20;
pub(super) const INTERACT: u32 = 0x21;
const SET_ENTITY_DATA: u32 = 0x27;
const CONTAINER_OPEN: u32 = 0x2e;
pub(super) const CONTAINER_CLOSE: u32 = 0x2f;
const INVENTORY_CONTENT: u32 = 0x31;
const INVENTORY_SLOT: u32 = 0x32;
const BLOCK_ENTITY_DATA: u32 = 0x38;
const PLAY_SOUND: u32 = 0x56;
pub(super) const ITEM_STACK_REQUEST: u32 = 0x93;
const ITEM_STACK_RESPONSE: u32 = 0x94;

const INVENTORY: i32 = 0;
const OFFHAND: i32 = 119;
const ARMOR: i32 = 120;
const UI: i32 = 124;
const CURSOR_TYPE: u8 = 59;
/// Bedrock brewing slot -> Java brewing slot
const BREWING: [usize; 5] = [3, 0, 1, 2, 4];
const MAX_CLICKS: usize = 512;
const CURSOR: (i32, usize) = (UI, 0);
const RESULT: (i32, usize) = (UI, 50);
const CRAFTING_DATA: u32 = 0x34;
/// Java crafting table window size before the player inventory
const TABLE_SIZE: usize = 10;

#[derive(Default)]
pub(super) struct Bridge {
    /// what the client was last told, per Bedrock window
    views: HashMap<i32, Vec<Option<Stack>>>,
    ids: HashMap<(i32, usize), i32>,
    next_id: i32,
    /// open container: Java window id, screen, Bedrock window type
    open: Option<(u8, Option<Screen>, i8)>,
    last_use: Option<[i32; 3]>,
    recipe_sent: Option<(Vec<Option<Stack>>, Option<Stack>)>,
    inv_open: bool,
    closing: Option<u8>,
    refused: Option<u8>,
    hold_until: Option<Instant>,
    ticks: u32,
    flags: HashMap<i32, u8>,
}

// ------------------------------------------------------------------ items

struct ItemMap {
    ids: Vec<Option<(i16, u32)>>,
    names: Vec<String>,
    shield: i16,
}

fn item_map() -> &'static ItemMap {
    static M: OnceLock<ItemMap> = OnceLock::new();
    M.get_or_init(|| {
        let t = Tables::get();
        let by: HashMap<&str, i16> = t.items.iter().map(|(n, id, ..)| (n.trim_start_matches("minecraft:"), *id)).collect();
        let names_by: HashMap<i16, String> = t.items.iter().map(|(n, id, ..)| (*id, if n.contains(':') { n.clone() } else { format!("minecraft:{n}") })).collect();
        let items = Items::get();
        let ids = (0..items.count() as i32)
            .map(|i| {
                let n = items.name(i);
                let id = by.get(n).or_else(|| by.get("info_update")).copied()?;
                let block = BlockState::by_name(n);
                let rid = if block.0 != 0 { t.block(block) } else { 0 };
                Some((id, rid))
            })
            .collect();
        let ids: Vec<Option<(i16, u32)>> = ids;
        let names = ids.iter().map(|x| x.and_then(|(id, _)| names_by.get(&id).cloned()).unwrap_or_default()).collect();
        ItemMap { ids, names, shield: by.get("shield").copied().unwrap_or(-1) }
    })
}

/// Little-endian NBT `{Damage: int}` used in item user data.
fn damage_nbt(w: &mut W, dmg: i32) {
    w.u8(10).u16le(0).u8(3).u16le(6).raw(b"Damage").i32le(dmg).u8(0);
}

pub(super) fn write_item(w: &mut W, s: Option<Stack>, sid: Option<i32>) {
    let m = item_map();
    let Some((s, (id, rid))) = s.and_then(|s| m.ids.get(s.item as usize).copied().flatten().map(|x| (s, x))) else {
        empty_item(w);
        return;
    };
    w.i16le(id).u16le(s.count as u16).vu32(0);
    match sid {
        Some(i) => w.bool(true).zz32(i),
        None => w.bool(false),
    };
    w.vu32(rid);
    w.bytes(&item_extra(s, id == m.shield).0);
}

fn item_extra(s: Stack, shield: bool) -> W {
    let mut e = W::new();
    let dmg = s.damage_value();
    if dmg > 0 {
        e.u16le(0xffff).u8(1);
        damage_nbt(&mut e, dmg);
    } else {
        e.u16le(0);
    }
    e.i32le(0).i32le(0);
    if shield {
        e.i64le(0);
    }
    e
}

/// CraftingData with one shaped recipe matching the grid exactly.
fn crafting_data(grid: &[Option<Stack>], size: usize, out: Option<Stack>) -> W {
    let m = item_map();
    let mut w = W::new();
    let cells: Vec<(usize, usize)> = (0..size * size).filter(|i| grid[*i].is_some()).map(|i| (i % size, i / size)).collect();
    let out = out.and_then(|o| m.ids.get(o.item as usize).copied().flatten().map(|x| (o, x)));
    match (out, cells.is_empty()) {
        (Some((o, (id, rid))), false) => {
            let x0 = cells.iter().map(|c| c.0).min().unwrap_or(0);
            let x1 = cells.iter().map(|c| c.0).max().unwrap_or(0);
            let y0 = cells.iter().map(|c| c.1).min().unwrap_or(0);
            let y1 = cells.iter().map(|c| c.1).max().unwrap_or(0);
            let (wd, ht) = (x1 - x0 + 1, y1 - y0 + 1);
            w.vu32(1).str("rime:grid").zz32(wd as i32).zz32(ht as i32).vu32((wd * ht) as u32);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    match grid[y * size + x].and_then(|s| m.names.get(s.item as usize).filter(|n| !n.is_empty())) {
                        Some(n) => w.vu32(1).str("name").str(n).zz32(32767).zz32(1),
                        None => w.vu32(0).zz32(32767).zz32(0),
                    };
                }
            }
            w.vu32(1).zz32(id as i32).u16le(o.count as u16).vu32(0).zz32(rid as i32);
            w.bytes(&item_extra(o, id == m.shield).0);
            w.uuid(uuid::Uuid::from_u128(0x7269_6d65_6772_6964));
            w.str("crafting_table").zz32(0).bool(true).bool(true).zz32(1).bool(false).vu32(1);
        }
        _ => {
            w.vu32(0);
        }
    }
    for _ in 0..7 {
        w.vu32(0);
    }
    w.vu32(0).vu32(0).vu32(0).bool(true);
    w
}

// --------------------------------------------------------------- entities

/// Bedrock identifier (without namespace) for a Java entity type.
pub(super) fn bedrock_entity(java: &str) -> Option<String> {
    const ALIAS: &[(&str, &str)] = &[
        ("evoker", "evocation_illager"),
        ("evoker_fangs", "evocation_fang"),
        ("experience_bottle", "xp_bottle"),
        ("experience_orb", "xp_orb"),
        ("eye_of_ender", "eye_of_ender_signal"),
        ("firework_rocket", "fireworks_rocket"),
        ("end_crystal", "ender_crystal"),
        ("tropical_fish", "tropicalfish"),
        ("villager", "villager_v2"),
        ("zombie_villager", "zombie_villager_v2"),
        ("zombified_piglin", "zombie_pigman"),
        ("trident", "thrown_trident"),
        ("fishing_bobber", "fishing_hook"),
        ("spectral_arrow", "arrow"),
        ("wind_charge", "wind_charge_projectile"),
        ("breeze_wind_charge", "breeze_wind_charge_projectile"),
        ("furnace_minecart", "minecart"),
        ("spawner_minecart", "minecart"),
        ("potion", "splash_potion"),
    ];
    const NONE: &[&str] = &["player", "item", "block_display", "item_display", "text_display", "interaction", "marker", "ominous_item_spawner", "giant", "illusioner", "painting"];
    if NONE.contains(&java) {
        return None;
    }
    if let Some((_, b)) = ALIAS.iter().find(|(j, _)| *j == java) {
        return Some(b.to_string());
    }
    if java.ends_with("_chest_boat") || java.ends_with("_chest_raft") {
        return Some("chest_boat".into());
    }
    if java.ends_with("_boat") || java.ends_with("_raft") {
        return Some("boat".into());
    }
    Some(java.to_string())
}

/// Every Bedrock identifier the bridge may spawn.
pub(super) fn shown_entities() -> Vec<String> {
    let mut v: Vec<String> = Registries::get()
        .entries("minecraft:entity_type")
        .map(|e| e.iter().filter_map(|n| bedrock_entity(n.trim_start_matches("minecraft:"))).collect())
        .unwrap_or_default();
    v.push("player".into());
    v.push("item".into());
    v.sort();
    v.dedup();
    v
}

fn bedrock_sound(j: &str) -> Option<String> {
    const T: &[(&str, &str)] = &[
        ("entity.generic.explode", "random.explode"),
        ("entity.item.pickup", "random.pop"),
        ("entity.experience_orb.pickup", "random.orb"),
        ("entity.player.levelup", "random.levelup"),
        ("entity.player.burp", "random.burp"),
        ("entity.generic.eat", "random.eat"),
        ("entity.generic.drink", "random.drink"),
        ("entity.player.hurt", "game.player.hurt"),
        ("entity.player.death", "game.player.die"),
        ("entity.player.attack.strong", "game.player.attack.strong"),
        ("block.chest.open", "random.chestopen"),
        ("block.chest.close", "random.chestclosed"),
        ("block.barrel.open", "block.barrel.open"),
        ("block.barrel.close", "block.barrel.close"),
        ("block.wooden_door.open", "random.door_open"),
        ("block.wooden_door.close", "random.door_close"),
        ("entity.arrow.shoot", "random.bow"),
        ("entity.arrow.hit", "random.bowhit"),
        ("entity.creeper.primed", "random.fuse"),
        ("entity.tnt.primed", "random.fuse"),
        ("entity.lightning_bolt.thunder", "ambient.weather.thunder"),
        ("block.anvil.use", "random.anvil_use"),
        ("block.anvil.land", "random.anvil_land"),
        ("block.fire.extinguish", "random.fizz"),
        ("item.flintandsteel.use", "fire.ignite"),
        ("entity.fishing_bobber.splash", "random.splash"),
        ("entity.fishing_bobber.throw", "random.bow"),
        ("entity.item.break", "random.break"),
        ("block.note_block.harp", "note.harp"),
        ("entity.villager.trade", "mob.villager.haggle"),
        ("block.portal.trigger", "portal.trigger"),
        ("entity.enderman.teleport", "mob.endermen.portal"),
    ];
    if let Some((_, b)) = T.iter().find(|(k, _)| *k == j) {
        return Some(b.to_string());
    }
    let p: Vec<&str> = j.split('.').collect();
    if p.len() == 3 && p[0] == "entity" {
        let k = match p[2] {
            "ambient" => "say",
            "hurt" | "death" | "step" => p[2],
            _ => return None,
        };
        return Some(format!("mob.{}.{k}", p[1]));
    }
    None
}

// ------------------------------------------------------------- containers

fn bedrock_window_type(sc: Screen, block: &str) -> Option<i8> {
    match sc {
        Screen::Rows(3) | Screen::Rows(6) => Some(0),
        Screen::Grid3 => Some(if block == "dropper" { 7 } else { 6 }),
        Screen::Hopper => Some(8),
        Screen::Furnace(CookKind::Blasting) => Some(27),
        Screen::Furnace(CookKind::Smoking) => Some(28),
        Screen::Furnace(_) => Some(2),
        Screen::Brewing => Some(4),
        _ => None,
    }
}

fn cont_java(sc: Screen, idx: usize) -> usize {
    if sc == Screen::Brewing {
        BREWING.get(idx).copied().unwrap_or(idx)
    } else {
        idx
    }
}

fn ui_view(inv: &Inventory) -> Vec<Option<Stack>> {
    let mut ui = vec![None; 51];
    ui[0] = inv.cursor;
    match inv.window {
        Window::Player => {
            for i in 0..4 {
                ui[28 + i] = inv.slots[1 + i];
            }
            ui[50] = inv.slots[0];
        }
        Window::Crafting(_) => {
            for i in 0..9 {
                ui[32 + i] = inv.table[1 + i];
            }
            ui[50] = inv.table[0];
        }
        _ => {}
    }
    ui
}

fn java_views(inv: &Inventory, open: Option<(u8, Option<Screen>, i8)>) -> Vec<(i32, Vec<Option<Stack>>)> {
    let mut v = vec![
        (INVENTORY, (36..45).chain(9..36).map(|i| inv.slots[i]).collect()),
        (OFFHAND, vec![inv.slots[45]]),
        (ARMOR, (5..9).map(|i| inv.slots[i]).collect()),
        (UI, ui_view(inv)),
    ];
    if let (Some((id, Some(sc), _)), Window::Container(jid, _, _)) = (open, inv.window) {
        if id == jid {
            v.push((id as i32, (0..sc.size()).map(|i| inv.ext.get(cont_java(sc, i)).copied().flatten()).collect()));
        }
    }
    v
}

/// A parsed item stack request action.
enum Op {
    Move { n: u8, src: Slot, dst: Slot },
    Swap { a: Slot, b: Slot },
    Drop { n: u8, src: Slot },
    Destroy { n: u8, src: Slot },
    Consume { n: u8, src: Slot },
    Craft { times: u8 },
    Nothing,
    Unsupported,
}

#[derive(Clone, Copy)]
struct Slot {
    ty: u8,
    slot: u8,
}

fn read_slot(r: &mut R) -> Result<Slot> {
    let ty = r.u8()?;
    if r.bool()? {
        r.i32le()?;
    }
    let slot = r.u8()?;
    let _stack_id = r.i32le()?;
    Ok(Slot { ty, slot })
}

/// Returns `None` when the rest of the packet cannot be parsed.
fn read_op(r: &mut R) -> Result<Option<Op>> {
    let ty = r.vu32()?;
    r.u8()?;
    Ok(Some(match ty {
        0 | 1 => {
            let n = r.u8()?;
            Op::Move { n, src: read_slot(r)?, dst: read_slot(r)? }
        }
        2 => Op::Swap { a: read_slot(r)?, b: read_slot(r)? },
        3 => {
            let n = r.u8()?;
            let src = read_slot(r)?;
            r.bool()?;
            Op::Drop { n, src }
        }
        4 => {
            let n = r.u8()?;
            Op::Destroy { n, src: read_slot(r)? }
        }
        5 => {
            let n = r.u8()?;
            Op::Consume { n, src: read_slot(r)? }
        }
        6 => {
            r.u8()?;
            Op::Nothing
        }
        7 | 17 => Op::Unsupported,
        8 => {
            r.zz32()?;
            r.zz32()?;
            Op::Unsupported
        }
        9 => {
            r.zz32()?;
            r.zz32()?;
            r.i32le()?;
            Op::Nothing
        }
        10 => {
            r.vu32()?;
            Op::Craft { times: r.u8()? }
        }
        11 => {
            r.vu32()?;
            r.u8()?;
            let k = r.vu32()?;
            for _ in 0..k.min(64) {
                let t = r.vu32()?;
                r.u8()?;
                match t {
                    1 => {
                        r.str(256)?;
                        r.zz32()?;
                    }
                    2 => {
                        r.str(1024)?;
                        r.u16le()?;
                    }
                    3 => {
                        r.str(256)?;
                    }
                    _ => {}
                }
                r.u16le()?;
            }
            Op::Unsupported
        }
        12 => {
            r.vu32()?;
            r.u8()?;
            Op::Unsupported
        }
        13 => {
            r.vu32()?;
            r.i32le()?;
            Op::Unsupported
        }
        14 => {
            r.i32le()?;
            r.u8()?;
            r.zz32()?;
            Op::Unsupported
        }
        15 | 16 => {
            r.str(256)?;
            r.u8()?;
            Op::Unsupported
        }
        18 => {
            let k = r.vu32()?;
            for _ in 0..k.min(64) {
                if r.vu32()? != 0 {
                    r.u8()?;
                    r.str(256)?;
                    r.zz32()?;
                } else {
                    r.u8()?;
                }
                r.u16le()?;
                r.vu32()?;
                let n = r.vu32()? as usize;
                r.take(n)?;
            }
            r.u8()?;
            Op::Nothing
        }
        _ => return Ok(None),
    }))
}

/// Mirror of the client's view while a request is applied.
struct Plan<'a> {
    views: HashMap<i32, Vec<Option<Stack>>>,
    clicks: Vec<Vec<u8>>,
    touched: Vec<(Slot, (i32, usize))>,
    craft: Option<u8>,
    s: &'a Session,
}

impl Plan<'_> {
    fn get(&self, l: (i32, usize)) -> Option<Stack> {
        self.views.get(&l.0).and_then(|v| v.get(l.1).copied()).flatten()
    }
    fn set(&mut self, l: (i32, usize), s: Option<Stack>) {
        if let Some(v) = self.views.get_mut(&l.0).and_then(|v| v.get_mut(l.1)) {
            *v = s.filter(|s| s.count > 0);
        }
    }
    fn click(&mut self, slot: i16, button: u8, mode: i32) -> bool {
        if self.clicks.len() >= MAX_CLICKS {
            return false;
        }
        let wid = self.s.br.open.map_or(0, |o| o.0 as i32);
        let mut b = Vec::new();
        b.vi(wid).vi(0).i16(slot).u8(button).vi(mode).vi(0).bool(false);
        self.clicks.push(java_packet("container_click", &b));
        true
    }
    fn java(&self, l: (i32, usize)) -> Option<i16> {
        self.s.java_slot(l.0, l.1)
    }
    fn touch(&mut self, sl: Slot, l: (i32, usize)) {
        self.touched.push((sl, l));
    }

    fn apply(&mut self, op: &Op) -> bool {
        match *op {
            Op::Nothing => true,
            Op::Craft { times } => {
                self.craft = Some(times.max(1));
                true
            }
            Op::Consume { n, src } => {
                let Some(a) = self.s.loc(src) else { return false };
                self.touch(src, a);
                let Some(s) = self.get(a).filter(|s| s.count >= n) else { return false };
                self.set(a, Some(Stack { count: s.count - n, ..s }));
                self.craft.is_some()
            }
            Op::Unsupported => false,
            Op::Move { n, src, dst } => {
                let (Some(a), Some(b)) = (self.s.loc(src), self.s.loc(dst)) else { return false };
                self.touch(src, a);
                self.touch(dst, b);
                self.move_items(n, a, b)
            }
            Op::Swap { a: sa, b: sb } => {
                let (Some(a), Some(b)) = (self.s.loc(sa), self.s.loc(sb)) else { return false };
                self.touch(sa, a);
                self.touch(sb, b);
                let ok = match (a == CURSOR, b == CURSOR) {
                    (true, true) => false,
                    (true, false) => self.java(b).is_some_and(|j| self.click(j, 0, 0)),
                    (false, true) => self.java(a).is_some_and(|j| self.click(j, 0, 0)),
                    (false, false) => {
                        let (Some(ja), Some(jb)) = (self.java(a), self.java(b)) else { return false };
                        self.get((UI, 0)).is_none() && self.click(ja, 0, 0) && self.click(jb, 0, 0) && self.click(ja, 0, 0)
                    }
                };
                if ok {
                    let (x, y) = (self.get(a), self.get(b));
                    self.set(a, y);
                    self.set(b, x);
                }
                ok
            }
            Op::Drop { n, src } => {
                let Some(a) = self.s.loc(src) else { return false };
                self.touch(src, a);
                let Some(s) = self.get(a).filter(|s| n > 0 && s.count >= n) else { return false };
                let all = n == s.count;
                let ok = if a == CURSOR {
                    if all {
                        self.click(-999, 0, 0)
                    } else {
                        (0..n).all(|_| self.click(-999, 1, 0))
                    }
                } else {
                    let Some(j) = self.java(a) else { return false };
                    if all {
                        self.click(j, 1, 4)
                    } else {
                        (0..n).all(|_| self.click(j, 0, 4))
                    }
                };
                self.set(a, Some(Stack { count: s.count - n, ..s }));
                ok
            }
            Op::Destroy { n, src } => {
                let Some(a) = self.s.loc(src) else { return false };
                self.touch(src, a);
                let Some(s) = self.get(a).filter(|s| s.count >= n) else { return false };
                if self.s.gamemode != 1 || self.s.br.open.is_some() {
                    return false;
                }
                let left = Some(Stack { count: s.count - n, ..s }).filter(|s| s.count > 0);
                if a.0 != UI {
                    let Some(j) = self.java(a) else { return false };
                    let mut b = Vec::new();
                    b.i16(j);
                    crate::game::write_slot(&mut b, left);
                    self.clicks.push(java_packet("set_creative_mode_slot", &b));
                }
                self.set(a, left);
                true
            }
        }
    }

    fn move_items(&mut self, n: u8, a: (i32, usize), b: (i32, usize)) -> bool {
        if a == RESULT {
            return self.take_result(n, b);
        }
        let Some(sv) = self.get(a).filter(|s| n > 0 && s.count >= n) else { return false };
        let dv = self.get(b);
        if dv.is_some_and(|d| !d.same(&sv) || d.count as u32 + n as u32 > sv.max() as u32) {
            return false;
        }
        let dc = dv.map_or(0, |d| d.count);
        let ok = match (a == CURSOR, b == CURSOR) {
            (true, true) => false,
            (true, false) => {
                let Some(jb) = self.java(b) else { return false };
                if dv.is_none() && n == sv.count {
                    self.click(jb, 0, 0)
                } else {
                    (0..n).all(|_| self.click(jb, 1, 0))
                }
            }
            (false, true) => {
                let Some(ja) = self.java(a) else { return false };
                if dv.is_none() {
                    self.click(ja, 0, 0) && (0..sv.count - n).all(|_| self.click(ja, 1, 0))
                } else {
                    self.click(ja, 0, 0) && self.click(ja, 0, 0) && (0..sv.count - n).all(|_| self.click(ja, 1, 0))
                }
            }
            (false, false) => {
                let (Some(ja), Some(jb)) = (self.java(a), self.java(b)) else { return false };
                self.get((UI, 0)).is_none()
                    && self.click(ja, 0, 0)
                    && (0..sv.count - n).all(|_| self.click(ja, 1, 0))
                    && if dv.is_none() { self.click(jb, 0, 0) } else { (0..n).all(|_| self.click(jb, 1, 0)) }
            }
        };
        if ok {
            self.set(a, Some(Stack { count: sv.count - n, ..sv }));
            self.set(b, Some(Stack { count: dc + n, ..sv }));
        }
        ok
    }
}

impl Plan<'_> {
    fn take_result(&mut self, n: u8, b: (i32, usize)) -> bool {
        let (Some(times), Some(r)) = (self.craft, self.get(RESULT)) else { return false };
        let dv = self.get(b);
        if dv.is_some_and(|d| !d.same(&r) || d.count as u32 + n as u32 > r.max() as u32) {
            return false;
        }
        let ok = if b == CURSOR {
            (0..times).all(|_| self.click(0, 0, 0))
        } else {
            let Some(jb) = self.java(b) else { return false };
            self.get(CURSOR).is_none() && (0..times).all(|_| self.click(0, 0, 0)) && if dv.is_none() { self.click(jb, 0, 0) } else { (0..n).all(|_| self.click(jb, 1, 0)) }
        };
        if ok {
            self.set(b, Some(Stack { count: dv.map_or(0, |d| d.count) + n, ..r }));
        }
        ok
    }
}

impl Session {
    fn me(&self) -> Option<Arc<crate::game::Player>> {
        self.st.all_players().into_iter().find(|p| p.eid == self.eid)
    }

    fn java_slot(&self, win: i32, idx: usize) -> Option<i16> {
        let open = self.br.open;
        let n = open.map(|o| o.1.map_or(TABLE_SIZE, |sc| sc.size()));
        let crafting = open.is_some_and(|o| o.1.is_none());
        let j = match (win, n) {
            (UI, None) if (28..=31).contains(&idx) => idx - 27,
            (UI, Some(_)) if crafting && (32..=40).contains(&idx) => idx - 31,
            (UI, _) if idx == 50 => 0,
            (INVENTORY, None) if idx < 36 => if idx < 9 { 36 + idx } else { idx },
            (INVENTORY, Some(n)) if idx < 36 => if idx < 9 { n + 27 + idx } else { n + idx - 9 },
            (OFFHAND, None) => 45,
            (ARMOR, None) if idx < 4 => 5 + idx,
            (w, Some(n)) if !crafting && open.is_some_and(|o| o.0 as i32 == w) && idx < n => cont_java(open?.1?, idx),
            _ => return None,
        };
        Some(j as i16)
    }

    fn loc(&self, s: Slot) -> Option<(i32, usize)> {
        let i = s.slot as usize;
        let cont = self.br.open.filter(|o| o.1.is_some()).map(|o| o.0 as i32);
        match s.ty {
            12 | 28 | 29 => (i < 36).then_some((INVENTORY, i)),
            6 => (i < 4).then_some((ARMOR, i)),
            34 => Some((OFFHAND, 0)),
            CURSOR_TYPE => Some(CURSOR),
            13 => (28..=40).contains(&i).then_some((UI, i)),
            14 | 60 => Some(RESULT),
            25 | 45 | 46 => Some((cont?, 0)),
            24 => Some((cont?, 1)),
            26 => Some((cont?, 2)),
            7 | 58 | 30 | 9 | 10 | 11 => Some((cont?, i)),
            _ => None,
        }
    }

    fn stack_id(&mut self, win: i32, idx: usize, s: Option<Stack>) -> i32 {
        if s.is_none() {
            self.br.ids.remove(&(win, idx));
            return 0;
        }
        self.br.next_id += 1;
        let id = self.br.next_id;
        self.br.ids.insert((win, idx), id);
        id
    }

    fn send_view(&mut self, win: i32, slots: &[Option<Stack>]) {
        let mut w = W::new();
        if win == UI {
            let old = self.br.views.get(&UI).cloned().unwrap_or_default();
            for i in (0..slots.len()).filter(|&i| i != 50 && old.get(i) != Some(&slots[i])) {
                let id = self.stack_id(UI, i, slots[i]);
                let ty = if i == 0 { CURSOR_TYPE } else { 13 };
                let mut w = W::new();
                w.vu32(UI as u32).vu32(i as u32).bool(true).u8(ty).bool(false).bool(false);
                write_item(&mut w, slots[i], Some(id));
                self.send(INVENTORY_SLOT, &w);
            }
            self.send_recipe(slots);
            return;
        }
        w.vu32(win as u32).vu32(slots.len() as u32);
        for (i, s) in slots.iter().enumerate() {
            let id = self.stack_id(win, i, *s);
            write_item(&mut w, *s, Some(id));
        }
        w.u8(0).bool(false);
        empty_item(&mut w);
        self.send(INVENTORY_CONTENT, &w);
    }

    fn send_recipe(&mut self, ui: &[Option<Stack>]) {
        let crafting = self.br.open.is_some_and(|o| o.1.is_none());
        let (grid, size) = if crafting { (ui[32..41].to_vec(), 3) } else { (ui[28..32].to_vec(), 2) };
        let key = (grid.clone(), ui[50]);
        if self.br.recipe_sent.as_ref() == Some(&key) {
            return;
        }
        self.br.recipe_sent = Some(key);
        let w = crafting_data(&grid, size, ui[50]);
        self.send(CRAFTING_DATA, &w);
    }

    /// Mirrors the Java inventory and open container onto the client.
    pub(super) fn sync_inventory(&mut self) {
        self.br.ticks += 1;
        if !self.spawned || self.br.ticks % 5 != 0 {
            return;
        }
        if self.br.hold_until.is_some_and(|t| Instant::now() < t) {
            return;
        }
        let Some(p) = self.me() else { return };
        let window = p.inv.lock().window;
        self.sync_window(window);
        let views = java_views(&p.inv.lock(), self.br.open);
        for (win, slots) in views {
            if self.br.views.get(&win) != Some(&slots) {
                self.send_view(win, &slots);
                self.br.views.insert(win, slots);
            }
        }
    }

    fn sync_window(&mut self, window: Window) {
        let id = match window {
            Window::Player => None,
            Window::Crafting(id) | Window::Container(id, ..) => Some(id),
        };
        if self.br.closing.is_some() && self.br.closing != id {
            self.br.closing = None;
        }
        if id.is_none() {
            self.br.refused = None;
        }
        if let Some((open, sc, ty)) = self.br.open {
            if id != Some(open) {
                self.br.open = None;
                self.br.views.remove(&(open as i32));
                let mut w = W::new();
                w.u8(open).u8(ty as u8).bool(true);
                self.send(CONTAINER_CLOSE, &w);
                let _ = sc;
            }
        }
        if self.br.open.is_some() || id.is_none() || self.br.closing == id || self.br.refused == id {
            return;
        }
        let ty = match window {
            Window::Container(_, sc, pos) => {
                let block = self.st.game.world.get_block(pos[0], pos[1], pos[2]).map(|b| b.name()).unwrap_or("");
                bedrock_window_type(sc, block).map(|t| (t, Some(sc), pos))
            }
            Window::Crafting(_) => {
                let pos = self.br.last_use.unwrap_or([self.pos[0].floor() as i32, self.pos[1].floor() as i32, self.pos[2].floor() as i32]);
                Some((1, None, pos))
            }
            _ => None,
        };
        let id = id.unwrap_or(0);
        match ty {
            Some((t, sc, pos)) => {
                if sc == Some(Screen::Rows(6)) {
                    self.pair_chest(pos);
                }
                self.br.open = Some((id, sc, t));
                let mut w = W::new();
                w.u8(id).u8(t as u8).block_coords(pos).zz64(-1);
                self.send(CONTAINER_OPEN, &w);
            }
            None => {
                self.br.refused = Some(id);
                let mut b = Vec::new();
                b.vi(id as i32);
                self.to_java(java_packet("container_close", &b));
                self.text(0, "§7This screen is not available on Bedrock yet.");
            }
        }
    }

    /// Links the two halves of a large chest client-side.
    fn pair_chest(&mut self, pos: [i32; 3]) {
        let world = &self.st.game.world;
        let Some(name) = world.get_block(pos[0], pos[1], pos[2]).map(|b| b.name()) else { return };
        let other = [[1, 0], [-1, 0], [0, 1], [0, -1]].into_iter().map(|[dx, dz]| [pos[0] + dx, pos[1], pos[2] + dz]).find(|q| {
            world.get_block(q[0], q[1], q[2]).is_some_and(|b| b.name() == name && b.prop("type").is_some_and(|t| t != "single"))
        });
        let Some(other) = other else { return };
        for (a, b, lead) in [(pos, other, true), (other, pos, false)] {
            let mut w = W::new();
            w.block_coords(a);
            w.u8(10).str("");
            w.u8(8).str("id").str("Chest");
            for (k, v) in [("x", a[0]), ("y", a[1]), ("z", a[2]), ("pairx", b[0]), ("pairz", b[2])] {
                w.u8(3).str(k).zz32(v);
            }
            w.u8(1).str("pairlead").u8(lead as u8);
            w.u8(0);
            self.send(BLOCK_ENTITY_DATA, &w);
        }
    }

    pub(super) fn on_interact(&mut self, r: &mut R) -> Result<()> {
        let action = r.u8()?;
        if action == 6 && self.br.open.is_none() {
            self.br.inv_open = true;
            let mut w = W::new();
            w.u8(0).u8((-1i8) as u8).block_coords([self.pos[0].floor() as i32, self.pos[1].floor() as i32, self.pos[2].floor() as i32]).zz64(self.eid as i64);
            self.send(CONTAINER_OPEN, &w);
        }
        Ok(())
    }

    pub(super) fn on_container_close(&mut self, r: &mut R) -> Result<()> {
        let win = r.u8()?;
        let ty = r.u8()?;
        let java_id = match self.br.open {
            Some((id, ..)) if id == win => {
                self.br.open = None;
                self.br.views.remove(&(id as i32));
                self.br.closing = Some(id);
                Some(id)
            }
            _ if win == 0 => {
                self.br.inv_open = false;
                Some(0)
            }
            _ => None,
        };
        if let Some(id) = java_id {
            let mut b = Vec::new();
            b.vi(id as i32);
            self.to_java(java_packet("container_close", &b));
        }
        let mut w = W::new();
        w.u8(win).u8(ty).bool(false);
        self.send(CONTAINER_CLOSE, &w);
        Ok(())
    }

    pub(super) fn on_item_stack_request(&mut self, r: &mut R) -> Result<()> {
        let n = r.vu32()?;
        if n > 64 {
            bail!("too many item stack requests");
        }
        let mut out = W::new();
        let mut responses = 0u32;
        let mut body = W::new();
        for _ in 0..n {
            let id = r.zz32()?;
            let k = r.vu32()?;
            if k > 64 {
                bail!("too many stack actions");
            }
            let mut ops = Vec::new();
            let mut parsed = true;
            for _ in 0..k {
                match read_op(r)? {
                    Some(op) => ops.push(op),
                    None => {
                        parsed = false;
                        break;
                    }
                }
            }
            if parsed {
                let names = r.vu32()?;
                for _ in 0..names.min(64) {
                    r.str(256)?;
                }
                r.i32le()?;
            }
            let mut plan = Plan { views: self.br.views.clone(), clicks: Vec::new(), touched: Vec::new(), craft: None, s: self };
            let ok = parsed && ops.iter().all(|op| plan.apply(op));
            let Plan { views, clicks, touched, .. } = plan;
            responses += 1;
            if ok {
                self.br.views = views;
                for c in clicks {
                    self.to_java(c);
                }
                self.br.hold_until = Some(Instant::now() + Duration::from_millis(200));
                self.write_response(&mut body, id, &touched);
            } else {
                body.u8(1).zz32(id).bool(false);
            }
            if !parsed {
                break;
            }
        }
        out.vu32(responses).raw(&body.0);
        self.send(ITEM_STACK_RESPONSE, &out);
        Ok(())
    }

    fn write_response(&mut self, w: &mut W, id: i32, touched: &[(Slot, (i32, usize))]) {
        let mut groups: Vec<(u8, Vec<(u8, (i32, usize))>)> = Vec::new();
        for (sl, l) in touched {
            match groups.iter_mut().find(|g| g.0 == sl.ty) {
                Some(g) => {
                    if !g.1.iter().any(|x| x.0 == sl.slot) {
                        g.1.push((sl.slot, *l));
                    }
                }
                None => groups.push((sl.ty, vec![(sl.slot, *l)])),
            }
        }
        w.u8(0).zz32(id).bool(true).vu32(groups.len() as u32);
        for (ty, slots) in groups {
            w.u8(ty).bool(false).vu32(slots.len() as u32);
            for (slot, l) in slots {
                let s = self.br.views.get(&l.0).and_then(|v| v.get(l.1).copied()).flatten();
                let sid = self.stack_id(l.0, l.1, s);
                w.u8(slot).u8(slot).u8(s.map_or(0, |s| s.count)).bool(true).zz32(sid).str("").str("").zz32(s.map_or(0, |s| s.damage_value()));
            }
        }
    }

    // ------------------------------------------------------ Java → Bedrock

    pub(super) fn used_block(&mut self, pos: [i32; 3]) {
        self.br.last_use = Some(pos);
    }

    pub(super) fn add_item_entity(&mut self, eid: i32, uuid: uuid::Uuid, pos: [f64; 3]) {
        let Some(p) = self.me() else { return };
        let Some(stack) = self.st.level_of_player(&p).item_entity_stack(eid) else { return };
        let mut w = W::new();
        w.zz64(eid as i64).var(eid as u64);
        write_item(&mut w, Some(stack), None);
        w.vec3([pos[0] as f32, pos[1] as f32, pos[2] as f32]).vec3([0.0; 3]).vu32(0).bool(false);
        self.send(ADD_ITEM_ENTITY, &w);
        self.tracked.insert(eid, Tracked { player: false, uuid });
    }

    pub(super) fn falling_variant(&self, eid: i32) -> Option<u32> {
        let p = self.me()?;
        self.st.level_of_player(&p).falling_state(eid).map(|s| Tables::get().block(s))
    }

    fn entity_flags(&mut self, eid: i32, java: u8) {
        if self.br.flags.get(&eid) == Some(&java) {
            return;
        }
        self.br.flags.insert(eid, java);
        let mut f: u64 = 1 << 48 | 1 << 49 | 1 << 35 | 1 << 14;
        for (jb, bb) in [(0x01, 0), (0x02, 1), (0x08, 3), (0x10, 57), (0x20, 5), (0x80, 32)] {
            if java & jb != 0 {
                f |= 1 << bb;
            }
        }
        if eid == self.eid {
            f |= 1 << 19;
        }
        let mut w = W::new();
        w.var(eid as u64).vu32(1).vu32(0).vu32(7).u8(7).zz64(f as i64).vu32(0).vu32(0).var(0);
        self.send(SET_ENTITY_DATA, &w);
    }

    fn equipment(&mut self, eid: i32) {
        let Some(p) = self.me() else { return };
        let Some(g) = self.st.level_of_player(&p).gear_of(eid) else { return };
        let mut w = W::new();
        w.var(eid as u64);
        write_item(&mut w, g[0], None);
        w.u8(0).u8(0).u8(0);
        self.send(MOB_EQUIPMENT, &w);
        let mut w = W::new();
        w.var(eid as u64);
        for s in [g[5], g[4], g[3], g[2], None] {
            write_item(&mut w, s, None);
        }
        self.send(MOB_ARMOR_EQUIPMENT, &w);
    }

    fn play_sound(&mut self, name: &str, pos: [f64; 3], volume: f32, pitch: f32) {
        let Some(b) = bedrock_sound(name.trim_start_matches("minecraft:")) else { return };
        let mut w = W::new();
        w.str(&b).block_coords([(pos[0] * 8.0) as i32, (pos[1] * 8.0) as i32, (pos[2] * 8.0) as i32]).f32(volume).f32(pitch).vu32(0).bool(false).bool(false).bool(false);
        self.send(PLAY_SOUND, &w);
    }

    fn entity_pos(&self, eid: i32) -> Option<[f64; 3]> {
        if eid == self.eid {
            return Some(self.pos);
        }
        let p = self.me()?;
        let g = self.st.level_of_player(&p);
        g.entity_snap(eid).map(|e| e.pos).or_else(|| g.players().into_iter().find(|q| q.eid == eid).map(|q| q.pose.lock().pos))
    }

    fn entity_event(&mut self, eid: i32, ev: u8) {
        let mut w = W::new();
        w.var(eid as u64).u8(ev).zz32(0).bool(false);
        self.send(ENTITY_EVENT, &w);
    }

    pub(super) fn weather(&mut self, ev: u8, v: f32) {
        let level = |w: &mut Self, id: i32, data: i32| {
            let mut b = W::new();
            b.zz32(id).vec3([0.0; 3]).zz32(data);
            w.send(LEVEL_EVENT, &b);
        };
        match ev {
            1 => {
                level(self, 3003, 0);
                level(self, 3004, 0);
            }
            2 => level(self, 3001, 65535),
            7 if v > 0.0 => level(self, 3001, (v.clamp(0.0, 1.0) * 65535.0) as i32),
            7 => level(self, 3003, 0),
            8 if v > 0.0 => level(self, 3002, (v.clamp(0.0, 1.0) * 65535.0) as i32),
            8 => level(self, 3004, 0),
            _ => {}
        }
    }

    fn known(&self, eid: i32) -> bool {
        eid == self.eid || self.tracked.contains_key(&eid)
    }

    /// Java packets not handled in `java_packet`.
    pub(super) fn java_extra(&mut self, pid: i32, r: &mut Reader) -> Result<()> {
        let cb = |name: &str| jid("play", "clientbound", name);
        if pid == cb("take_item_entity") {
            let item = r.varint()?;
            let by = r.varint()?;
            if self.tracked.contains_key(&item) {
                let mut w = W::new();
                w.var(item as u64).vu32(by as u32);
                self.send(TAKE_ITEM_ENTITY, &w);
            }
        } else if pid == cb("set_entity_data") {
            let eid = r.varint()?;
            if self.known(eid) && r.u8()? == 0 && r.varint()? == 0 {
                let f = r.u8()?;
                self.entity_flags(eid, f);
            }
        } else if pid == cb("set_equipment") {
            let eid = r.varint()?;
            if self.tracked.contains_key(&eid) {
                self.equipment(eid);
            }
        } else if pid == cb("sound") || pid == cb("sound_entity") {
            let id = r.varint()?;
            let name = if id == 0 {
                r.string(256)?.to_string()
            } else {
                Registries::get().entries("minecraft:sound_event").and_then(|e| e.get(id as usize - 1)).map(|s| s.to_string()).unwrap_or_default()
            };
            if id == 0 && r.bool()? {
                r.f32()?;
            }
            let _cat = r.varint()?;
            let pos = if pid == cb("sound") {
                [r.i32()? as f64 / 8.0, r.i32()? as f64 / 8.0, r.i32()? as f64 / 8.0]
            } else {
                let eid = r.varint()?;
                let Some(p) = self.entity_pos(eid) else { return Ok(()) };
                p
            };
            let vol = r.f32()?;
            let pitch = r.f32()?;
            self.play_sound(&name, pos, vol, pitch);
        } else if pid == cb("level_event") {
            let ev = r.i32()?;
            let v = r.i64()?;
            let data = r.i32()?;
            if ev == 2001 {
                let pos = [(v >> 38) as i32, (v << 52 >> 52) as i32, (v << 26 >> 38) as i32];
                let mut w = W::new();
                w.zz32(2001).vec3([pos[0] as f32 + 0.5, pos[1] as f32 + 0.5, pos[2] as f32 + 0.5]).zz32(Tables::get().block(BlockState(data as u16)) as i32);
                self.send(LEVEL_EVENT, &w);
            }
        } else if pid == cb("damage_event") {
            let eid = r.varint()?;
            if self.known(eid) {
                self.entity_event(eid, 2);
            }
        } else if pid == cb("entity_event") {
            let eid = r.i32()?;
            let ev = r.u8()?;
            if ev == 3 && self.tracked.contains_key(&eid) {
                self.entity_event(eid, 3);
            }
        } else if pid == cb("animate") {
            let eid = r.varint()?;
            let action = r.u8()?;
            let (a, hand) = match action {
                0 => (1, 0),
                3 => (1, 1),
                4 => (4, 0),
                5 => (5, 0),
                _ => return Ok(()),
            };
            if self.tracked.contains_key(&eid) {
                let mut w = W::new();
                w.u8(a).var(eid as u64).f32(0.0).bool(false).u8(hand);
                self.send(ANIMATE, &w);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_names() {
        assert_eq!(bedrock_entity("zombified_piglin").as_deref(), Some("zombie_pigman"));
        assert_eq!(bedrock_entity("oak_chest_boat").as_deref(), Some("chest_boat"));
        assert_eq!(bedrock_entity("cow").as_deref(), Some("cow"));
        assert!(bedrock_entity("text_display").is_none());
    }

    #[test]
    fn sounds() {
        assert_eq!(bedrock_sound("entity.zombie.ambient").as_deref(), Some("mob.zombie.say"));
        assert_eq!(bedrock_sound("entity.item.pickup").as_deref(), Some("random.pop"));
        assert!(bedrock_sound("block.stone.place").is_none());
    }

    #[test]
    fn item_encoding() {
        let diamond = Items::get().id("diamond").unwrap();
        let mut w = W::new();
        write_item(&mut w, Some(Stack::new(diamond, 5)), Some(7));
        let mut r = R::new(&w.0);
        assert!(r.i16le().unwrap() > 0);
        assert_eq!(r.u16le().unwrap(), 5);
        r.vu32().unwrap();
        assert!(r.bool().unwrap());
        assert_eq!(r.zz32().unwrap(), 7);
        r.vu32().unwrap();
        let n = r.vu32().unwrap() as usize;
        r.take(n).unwrap();
        assert_eq!(r.left(), 0);
    }

    #[test]
    fn brewing_slots_round_trip() {
        let mut seen: Vec<usize> = BREWING.to_vec();
        seen.sort();
        assert_eq!(seen, vec![0, 1, 2, 3, 4]);
    }
}
