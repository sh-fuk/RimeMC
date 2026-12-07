package org.bukkit.event.entity;

import java.util.ArrayList;
import java.util.List;

import org.bukkit.entity.LivingEntity;
import org.bukkit.event.HandlerList;
import org.bukkit.inventory.ItemStack;

public class EntityDeathEvent extends EntityEvent {
    private static final HandlerList handlers = new HandlerList();
    private final List<ItemStack> drops;
    private int exp;
    public EntityDeathEvent(LivingEntity what, List<ItemStack> drops) { this(what, drops, 0); }
    public EntityDeathEvent(LivingEntity what, List<ItemStack> drops, int exp) { super(what); this.drops = drops == null ? new ArrayList<>() : drops; this.exp = exp; }
    @Override public LivingEntity getEntity() { return (LivingEntity) entity; }
    public List<ItemStack> getDrops() { return drops; }
    public int getDroppedExp() { return exp; }
    public void setDroppedExp(int e) { exp = e; }
    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }
}
