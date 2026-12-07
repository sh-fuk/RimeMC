package org.bukkit.event.entity;

import org.bukkit.entity.Entity;
import org.bukkit.event.Cancellable;
import org.bukkit.event.HandlerList;

public class EntityDamageEvent extends EntityEvent implements Cancellable {
    private static final HandlerList handlers = new HandlerList();
    private final DamageCause cause;
    private double damage;
    private boolean cancel;
    public EntityDamageEvent(Entity damagee, DamageCause cause, double damage) { super(damagee); this.cause = cause; this.damage = damage; }
    public DamageCause getCause() { return cause; }
    public double getDamage() { return damage; }
    public void setDamage(double d) { damage = d; }
    public double getFinalDamage() { return damage; }
    @Override public boolean isCancelled() { return cancel; }
    @Override public void setCancelled(boolean c) { cancel = c; }
    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }

    public enum DamageCause {
        KILL, WORLD_BORDER, CONTACT, ENTITY_ATTACK, ENTITY_SWEEP_ATTACK, PROJECTILE, SUFFOCATION, FALL, FIRE, FIRE_TICK, MELTING, LAVA, DROWNING,
        BLOCK_EXPLOSION, ENTITY_EXPLOSION, VOID, LIGHTNING, SUICIDE, STARVATION, POISON, MAGIC, WITHER, FALLING_BLOCK, THORNS, DRAGON_BREATH,
        CUSTOM, FLY_INTO_WALL, HOT_FLOOR, CAMPFIRE, CRAMMING, DRYOUT, FREEZE, SONIC_BOOM
    }
}
