package dev.rime.bukkit;

import java.util.UUID;

import org.bukkit.Location;
import org.bukkit.Server;
import org.bukkit.World;
import org.bukkit.entity.EntityType;
import org.bukkit.entity.Item;
import org.bukkit.entity.LivingEntity;
import org.bukkit.inventory.ItemStack;

/** A non-player entity, looked up by entity id on every call. */
class RimeEntity implements LivingEntity {
    final int eid;
    private final EntityType type;
    private final UUID uuid;

    RimeEntity(int eid, EntityType type, UUID uuid) { this.eid = eid; this.type = type == null ? EntityType.UNKNOWN : type; this.uuid = uuid; }

    static RimeEntity of(int eid) {
        String[] i = Bridge.entityInfo(eid);
        if (i == null) return null;
        return new RimeEntity(eid, EntityType.fromName(i[0]), UUID.fromString(i[1]));
    }

    @Override public Location getLocation() {
        String[] i = Bridge.entityInfo(eid);
        if (i == null) return new Location(RimeWorld.INSTANCE, 0, 0, 0);
        return new Location(RimeWorld.INSTANCE, Double.parseDouble(i[2]), Double.parseDouble(i[3]), Double.parseDouble(i[4]), Float.parseFloat(i[5]), Float.parseFloat(i[6]));
    }
    @Override public World getWorld() { return RimeWorld.INSTANCE; }
    @Override public boolean teleport(Location l) { Bridge.dispatchConsole("tp " + uuid + " " + l.getX() + " " + l.getY() + " " + l.getZ() + " " + l.getYaw() + " " + l.getPitch()); return true; }
    @Override public UUID getUniqueId() { return uuid; }
    @Override public int getEntityId() { return eid; }
    @Override public EntityType getType() { return type; }
    @Override public void remove() { Bridge.removeEntity(eid); }
    @Override public boolean isDead() { return Bridge.entityInfo(eid) == null; }
    @Override public boolean isValid() { return !isDead(); }
    @Override public String getCustomName() {
        String[] i = Bridge.entityInfo(eid);
        return i == null || i[8].isEmpty() ? null : i[8];
    }
    @Override public double getHealth() { return Bridge.entityHealth(eid); }
    @Override public void setHealth(double h) { Bridge.setEntityHealth(eid, h); }
    @Override public double getMaxHealth() { return Math.max(getHealth(), 1.0); }
    @Override public void damage(double amount) { Bridge.dispatchConsole("damage " + uuid + " " + amount); }
    @Override public void sendMessage(String message) {}
    @Override public void sendMessage(String... messages) {}
    @Override public String getName() { String n = getCustomName(); return n != null ? n : type.name(); }
    @Override public boolean isOp() { return false; }
    @Override public boolean hasPermission(String permission) { return false; }
    @Override public Server getServer() { return RimeServer.INSTANCE; }
    @Override public boolean equals(Object o) { return o instanceof RimeEntity && ((RimeEntity) o).eid == eid; }
    @Override public int hashCode() { return eid; }
    @Override public String toString() { return "RimeEntity{" + type + ",id=" + eid + "}"; }

    /** An item that is about to be (or was) dropped. */
    static Item item(ItemStack stack, Location at) {
        return new Item() {
            @Override public ItemStack getItemStack() { return stack; }
            @Override public Location getLocation() { return at; }
            @Override public World getWorld() { return RimeWorld.INSTANCE; }
            @Override public boolean teleport(Location location) { return false; }
            @Override public UUID getUniqueId() { return new UUID(0, 0); }
            @Override public int getEntityId() { return -1; }
            @Override public EntityType getType() { return EntityType.ITEM; }
            @Override public void remove() {}
            @Override public boolean isDead() { return false; }
            @Override public boolean isValid() { return true; }
            @Override public String getCustomName() { return null; }
            @Override public void sendMessage(String message) {}
            @Override public void sendMessage(String... messages) {}
            @Override public String getName() { return "Item"; }
            @Override public boolean isOp() { return false; }
            @Override public boolean hasPermission(String permission) { return false; }
            @Override public Server getServer() { return RimeServer.INSTANCE; }
        };
    }
}
