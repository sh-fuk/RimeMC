//! More Bukkit natives (inventories, entities, world) and the events that
//! fire only when a plugin listens for them.

use std::sync::Arc;

use jni::objects::{JClass, JObject, JObjectArray, JString, JValue};
use jni::sys::{jboolean, jdouble, jint, jobject, jobjectArray, JNI_FALSE, JNI_TRUE};
use jni::{JNIEnv, NativeMethod};
use parking_lot::RwLock;

use super::{call, js, player, rs, state, strings};
use crate::data::{Items, Stack};
use crate::game::Game;

static WANTED: RwLock<Vec<String>> = RwLock::new(Vec::new());

/// True when some plugin handles one of these event classes.
pub fn wants(events: &[&str]) -> bool {
    super::active() && WANTED.read().iter().any(|w| events.contains(&w.as_str()))
}

pub(super) fn natives() -> Vec<NativeMethod> {
    fn m(name: &str, sig: &str, f: *mut std::ffi::c_void) -> NativeMethod {
        NativeMethod { name: name.into(), sig: sig.into(), fn_ptr: f }
    }
    const S: &str = "Ljava/lang/String;";
    vec![
        m("setWanted", &format!("([{S})V"), n_set_wanted as *mut _),
        m("inventory", &format!("({S})[{S}"), n_inventory as *mut _),
        m("setSlot", &format!("({S}I{S}I)Z"), n_set_slot as *mut _),
        m("heldSlot", &format!("({S})I"), n_held_slot as *mut _),
        m("entityIdOf", &format!("({S})I"), n_entity_id_of as *mut _),
        m("setHealth", &format!("({S}D)V"), n_set_health as *mut _),
        m("food", &format!("({S})I"), n_food as *mut _),
        m("setFood", &format!("({S}I)V"), n_set_food as *mut _),
        m("xp", &format!("({S})[D"), n_xp as *mut _),
        m("entities", &format!("()[{S}"), n_entities as *mut _),
        m("entityInfo", &format!("(I)[{S}"), n_entity_info as *mut _),
        m("entityHealth", "(I)D", n_entity_health as *mut _),
        m("setEntityHealth", "(ID)V", n_set_entity_health as *mut _),
        m("spawnEntity", &format!("({S}DDD)I"), n_spawn_entity as *mut _),
        m("removeEntity", "(I)Z", n_remove_entity as *mut _),
        m("dropItem", &format!("(DDD{S}IZ)V"), n_drop_item as *mut _),
        m("highestBlockY", "(II)I", n_highest_block_y as *mut _),
    ]
}

fn bool_j(b: bool) -> jboolean {
    if b {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

fn string_array(env: &mut JNIEnv, v: &[String]) -> jobjectArray {
    let r = (|| -> jni::errors::Result<jobjectArray> {
        let arr = env.new_object_array(v.len() as i32, "java/lang/String", JObject::null())?;
        for (i, n) in v.iter().enumerate() {
            let s = env.new_string(n)?;
            env.set_object_array_element(&arr, i as i32, s)?;
        }
        Ok(arr.into_raw())
    })();
    r.unwrap_or(std::ptr::null_mut())
}

fn double_array(env: &mut JNIEnv, v: &[f64]) -> jobject {
    match env.new_double_array(v.len() as i32) {
        Ok(a) => {
            let _ = env.set_double_array_region(&a, 0, v);
            a.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// The level holding a non-player entity.
fn level_of(eid: i32) -> Option<Arc<Game>> {
    let st = state()?;
    st.levels().into_iter().find(|g| g.entity_snap(eid).is_some()).cloned()
}

fn stack_str(s: Option<Stack>) -> String {
    s.map(|s| format!("{} {}", Items::get().name(s.item), s.count)).unwrap_or_default()
}

extern "system" fn n_set_wanted(mut env: JNIEnv, _: JClass, names: JObjectArray) {
    let v = strings(&mut env, JObject::from(names)).unwrap_or_default();
    *WANTED.write() = v;
}

extern "system" fn n_inventory(mut env: JNIEnv, _: JClass, name: JString) -> jobjectArray {
    let n = rs(&mut env, &name);
    let v: Vec<String> = player(&n).map(|p| p.inv.lock().slots.iter().map(|s| stack_str(*s)).collect()).unwrap_or_default();
    string_array(&mut env, &v)
}

extern "system" fn n_set_slot(mut env: JNIEnv, _: JClass, name: JString, slot: jint, material: JString, count: jint) -> jboolean {
    let (n, m) = (rs(&mut env, &name), rs(&mut env, &material));
    let (Some(st), Some(p)) = (state(), player(&n)) else { return JNI_FALSE };
    if !(0..46).contains(&slot) {
        return JNI_FALSE;
    }
    let stack = if m.is_empty() || count <= 0 {
        None
    } else {
        let Some(id) = Items::get().id(&m).filter(|i| *i != 0) else { return JNI_FALSE };
        Some(Stack::new(id, count.clamp(1, 99) as u8))
    };
    p.inv.lock().set(slot as usize, stack);
    st.level_of_player(&p).flush_inventory(&p);
    JNI_TRUE
}

extern "system" fn n_held_slot(mut env: JNIEnv, _: JClass, name: JString) -> jint {
    let n = rs(&mut env, &name);
    player(&n).map(|p| p.held.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(0)
}

extern "system" fn n_entity_id_of(mut env: JNIEnv, _: JClass, name: JString) -> jint {
    let n = rs(&mut env, &name);
    player(&n).map(|p| p.eid).unwrap_or(-1)
}

extern "system" fn n_set_health(mut env: JNIEnv, _: JClass, name: JString, h: jdouble) {
    let n = rs(&mut env, &name);
    if let Some(p) = player(&n) {
        let mut v = p.vit.lock();
        v.living.set_health(h as f32);
        v.dirty = true;
    }
}

extern "system" fn n_food(mut env: JNIEnv, _: JClass, name: JString) -> jint {
    let n = rs(&mut env, &name);
    player(&n).map(|p| p.vit.lock().food).unwrap_or(0)
}

extern "system" fn n_set_food(mut env: JNIEnv, _: JClass, name: JString, food: jint) {
    let n = rs(&mut env, &name);
    if let Some(p) = player(&n) {
        let mut v = p.vit.lock();
        v.food = food.clamp(0, 20);
        v.dirty = true;
    }
}

extern "system" fn n_xp(mut env: JNIEnv, _: JClass, name: JString) -> jobject {
    let n = rs(&mut env, &name);
    let Some(p) = player(&n) else { return std::ptr::null_mut() };
    let v = {
        let v = p.vit.lock();
        [v.xp_level as f64, v.xp_progress as f64, v.xp_total as f64]
    };
    double_array(&mut env, &v)
}

/// `eid type uuid` for every non-player entity in every dimension.
extern "system" fn n_entities(mut env: JNIEnv, _: JClass) -> jobjectArray {
    let v: Vec<String> = state()
        .map(|st| st.levels().iter().flat_map(|g| g.entity_snaps()).map(|e| format!("{} {} {}", e.eid, e.ty, e.uuid)).collect())
        .unwrap_or_default();
    string_array(&mut env, &v)
}

/// `[type, uuid, x, y, z, yaw, pitch, dimension, customName]` or null.
extern "system" fn n_entity_info(mut env: JNIEnv, _: JClass, eid: jint) -> jobjectArray {
    let Some(g) = level_of(eid) else { return std::ptr::null_mut() };
    let Some(e) = g.entity_snap(eid) else { return std::ptr::null_mut() };
    let v = vec![e.ty, e.uuid.to_string(), e.pos[0].to_string(), e.pos[1].to_string(), e.pos[2].to_string(), e.rot[0].to_string(), e.rot[1].to_string(), format!("{:?}", g.dim), e.custom_name.unwrap_or_default()];
    string_array(&mut env, &v)
}

extern "system" fn n_entity_health(_: JNIEnv, _: JClass, eid: jint) -> jdouble {
    level_of(eid).and_then(|g| g.with_mob(eid, |l, _, _| l.health as f64)).unwrap_or(0.0)
}

extern "system" fn n_set_entity_health(_: JNIEnv, _: JClass, eid: jint, h: jdouble) {
    if let Some(g) = level_of(eid) {
        g.with_mob(eid, |l, _, _| l.set_health(h as f32));
    }
}

extern "system" fn n_spawn_entity(mut env: JNIEnv, _: JClass, ty: JString, x: jdouble, y: jdouble, z: jdouble) -> jint {
    let t = rs(&mut env, &ty);
    let Some(st) = state() else { return -1 };
    let Some(mt) = crate::game::mob::MobType::from_name(t.trim_start_matches("minecraft:")) else { return -1 };
    st.game.spawn_mob(mt, [x, y, z], true)
}

extern "system" fn n_remove_entity(_: JNIEnv, _: JClass, eid: jint) -> jboolean {
    bool_j(level_of(eid).is_some_and(|g| g.discard(eid)))
}

extern "system" fn n_drop_item(mut env: JNIEnv, _: JClass, x: jdouble, y: jdouble, z: jdouble, material: JString, count: jint, naturally: jboolean) {
    let m = rs(&mut env, &material);
    let Some(st) = state() else { return };
    let Some(id) = Items::get().id(&m).filter(|i| *i != 0) else { return };
    let vel = if naturally != 0 {
        use rand::Rng;
        let mut r = rand::thread_rng();
        [r.gen_range(-0.1..0.1), 0.2, r.gen_range(-0.1..0.1)]
    } else {
        [0.0; 3]
    };
    st.game.spawn_item([x, y, z], Stack::new(id, count.clamp(1, 99) as u8), vel, 10);
}

extern "system" fn n_highest_block_y(_: JNIEnv, _: JClass, x: jint, z: jint) -> jint {
    state().and_then(|st| st.game.world.surface_y(x, z)).map(|y| y - 1).unwrap_or(-64)
}

// ------------------------------------------------------------------ events

/// PlayerMoveEvent: true when cancelled.
pub fn player_move(name: &str, from: [f64; 5], to: [f64; 5]) -> bool {
    call(false, |env, c| {
        let n = env.new_string(name)?;
        let a: Vec<JValue> = std::iter::once(JValue::Object(&n)).chain(from.iter().chain(to.iter()).map(|v| JValue::Double(*v))).collect();
        env.call_static_method(c, "move", "(Ljava/lang/String;DDDDDDDDDD)Z", &a)?.z()
    })
}

/// PlayerInteractEvent (action: 0 right block, 1 right air, 2 left block, 3 left air): true when cancelled.
pub fn player_interact(name: &str, action: i32, block: Option<[i32; 3]>, face: i32) -> bool {
    call(false, |env, c| {
        let n = env.new_string(name)?;
        let b = block.unwrap_or([0; 3]);
        env.call_static_method(c, "interact", "(Ljava/lang/String;IZIIII)Z", &[JValue::Object(&n), JValue::Int(action), JValue::Bool(block.is_some() as u8), JValue::Int(b[0]), JValue::Int(b[1]), JValue::Int(b[2]), JValue::Int(face)])?.z()
    })
}

/// PlayerDeathEvent: the death message to show (None = none).
pub fn player_death(name: &str, msg: &str) -> Option<String> {
    call(Some(msg.to_string()), |env, c| {
        let (n, m) = (env.new_string(name)?, env.new_string(msg)?);
        let r = env.call_static_method(c, "death", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(&n), JValue::Object(&m)])?.l()?;
        if r.is_null() {
            return Ok(None);
        }
        Ok(Some(env.get_string(&JString::from(r))?.into()))
    })
}

/// PlayerRespawnEvent: the respawn position chosen by plugins.
pub fn player_respawn(name: &str, pos: [f64; 3]) -> [f64; 3] {
    call(pos, |env, c| {
        let n = env.new_string(name)?;
        let r = env.call_static_method(c, "respawn", "(Ljava/lang/String;DDD)[D", &[JValue::Object(&n), JValue::Double(pos[0]), JValue::Double(pos[1]), JValue::Double(pos[2])])?.l()?;
        if r.is_null() {
            return Ok(pos);
        }
        let arr = jni::objects::JDoubleArray::from(r);
        let mut out = [0.0; 3];
        env.get_double_array_region(&arr, 0, &mut out)?;
        Ok(out)
    })
}

/// EntityDamage(ByEntity)Event: the damage to deal, or None when cancelled.
pub fn entity_damage(victim: i32, victim_player: Option<&str>, damager: Option<i32>, cause: &str, amount: f32) -> Option<f32> {
    let r = call(amount as f64, |env, c| {
        let (n, k) = (env.new_string(victim_player.unwrap_or(""))?, env.new_string(cause)?);
        env.call_static_method(c, "damage", "(ILjava/lang/String;ILjava/lang/String;D)D", &[JValue::Int(victim), JValue::Object(&n), JValue::Int(damager.unwrap_or(-1)), JValue::Object(&k), JValue::Double(amount as f64)])?.d()
    });
    (r >= 0.0).then_some(r as f32)
}

/// PlayerDropItemEvent: true when cancelled.
pub fn player_drop(name: &str, item: &str, count: i32) -> bool {
    call(false, |env, c| {
        let (n, m) = (env.new_string(name)?, env.new_string(item)?);
        env.call_static_method(c, "drop", "(Ljava/lang/String;Ljava/lang/String;I)Z", &[JValue::Object(&n), JValue::Object(&m), JValue::Int(count)])?.z()
    })
}

/// EntityDeathEvent for a mob.
pub fn entity_death(eid: i32, ty: &str, killer: Option<&str>) {
    call((), |env, c| {
        let (t, k) = (env.new_string(ty)?, env.new_string(killer.unwrap_or(""))?);
        env.call_static_method(c, "entityDeath", "(ILjava/lang/String;Ljava/lang/String;)V", &[JValue::Int(eid), JValue::Object(&t), JValue::Object(&k)])?;
        Ok(())
    });
}

/// PlayerToggleSneakEvent.
pub fn player_sneak(name: &str, sneaking: bool) {
    call((), |env, c| {
        let n = env.new_string(name)?;
        env.call_static_method(c, "sneak", "(Ljava/lang/String;Z)V", &[JValue::Object(&n), JValue::Bool(sneaking as u8)])?;
        Ok(())
    });
}

/// Bukkit `DamageCause` name for a damage type.
pub fn damage_cause(ty: &str, projectile: bool, by_entity: bool) -> &'static str {
    match ty {
        _ if projectile => "PROJECTILE",
        "fall" | "stalagmite" => "FALL",
        "in_fire" | "campfire" => "FIRE",
        "on_fire" => "FIRE_TICK",
        "lava" => "LAVA",
        "hot_floor" => "HOT_FLOOR",
        "drown" => "DROWNING",
        "in_wall" => "SUFFOCATION",
        "cactus" | "sweet_berry_bush" => "CONTACT",
        "starve" => "STARVATION",
        "out_of_world" => "VOID",
        "magic" | "indirect_magic" => "MAGIC",
        "wither" => "WITHER",
        "lightning_bolt" => "LIGHTNING",
        "freeze" => "FREEZE",
        "fly_into_wall" => "FLY_INTO_WALL",
        "explosion" | "player_explosion" if by_entity => "ENTITY_EXPLOSION",
        "explosion" | "bad_respawn_point" => "BLOCK_EXPLOSION",
        "thorns" => "THORNS",
        "sonic_boom" => "SONIC_BOOM",
        "dragon_breath" => "DRAGON_BREATH",
        "falling_block" | "falling_anvil" | "falling_stalactite" => "FALLING_BLOCK",
        "generic_kill" => "KILL",
        "player_attack" | "mob_attack" | "mob_attack_no_aggro" | "sting" => "ENTITY_ATTACK",
        _ if by_entity => "ENTITY_ATTACK",
        _ => "CUSTOM",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn causes() {
        assert_eq!(super::damage_cause("fall", false, false), "FALL");
        assert_eq!(super::damage_cause("arrow", true, true), "PROJECTILE");
        assert_eq!(super::damage_cause("explosion", false, true), "ENTITY_EXPLOSION");
        assert_eq!(super::damage_cause("something", false, false), "CUSTOM");
    }
}
