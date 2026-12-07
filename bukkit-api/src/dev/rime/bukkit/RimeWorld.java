package dev.rime.bukkit;

import java.util.ArrayList;
import java.util.Locale;
import java.util.UUID;
import java.util.List;

import org.bukkit.Location;
import org.bukkit.Material;
import org.bukkit.World;
import org.bukkit.block.Block;
import org.bukkit.entity.Entity;
import org.bukkit.entity.EntityType;
import org.bukkit.entity.Item;
import org.bukkit.entity.LivingEntity;
import org.bukkit.entity.Player;
import org.bukkit.inventory.ItemStack;

final class RimeWorld implements World {
    static final RimeWorld INSTANCE = new RimeWorld();
    @Override public String getName() { return "world"; }
    @Override public Block getBlockAt(int x, int y, int z) { return new RimeBlock(x, y, z); }
    @Override public Block getBlockAt(Location l) { return getBlockAt(l.getBlockX(), l.getBlockY(), l.getBlockZ()); }
    @Override public long getTime() { return Math.floorMod(Bridge.worldTime(), 24000L); }
    @Override public void setTime(long time) { Bridge.setWorldTime(time); }
    @Override public long getFullTime() { return Bridge.worldTime(); }
    @Override public List<Player> getPlayers() { return new ArrayList<>(RimeServer.INSTANCE.getOnlinePlayers()); }
    @Override public Location getSpawnLocation() { return new Location(this, 0, 64, 0); }
    @Override public List<Entity> getEntities() {
        List<Entity> out = new ArrayList<>(getPlayers());
        for (String line : Bridge.entities()) {
            String[] p = line.split(" ");
            out.add(new RimeEntity(Integer.parseInt(p[0]), EntityType.fromName(p[1]), UUID.fromString(p[2])));
        }
        return out;
    }
    @Override public List<LivingEntity> getLivingEntities() {
        List<LivingEntity> out = new ArrayList<>();
        for (Entity e : getEntities()) if (e instanceof LivingEntity && e.getType().isAlive()) out.add((LivingEntity) e);
        return out;
    }
    @Override public Entity spawnEntity(Location l, EntityType type) {
        int eid = Bridge.spawnEntity(type.getName(), l.getX(), l.getY(), l.getZ());
        if (eid < 0) throw new IllegalArgumentException("Cannot spawn an entity of type " + type);
        return RimeEntity.of(eid);
    }
    @Override public Item dropItem(Location l, ItemStack item) {
        Bridge.dropItem(l.getX(), l.getY(), l.getZ(), item.getType().name().toLowerCase(Locale.ROOT), item.getAmount(), false);
        return RimeEntity.item(item, l);
    }
    @Override public Item dropItemNaturally(Location l, ItemStack item) {
        Bridge.dropItem(l.getX(), l.getY(), l.getZ(), item.getType().name().toLowerCase(Locale.ROOT), item.getAmount(), true);
        return RimeEntity.item(item, l);
    }
    @Override public int getHighestBlockYAt(int x, int z) { return Bridge.highestBlockY(x, z); }
    @Override public Block getHighestBlockAt(int x, int z) { return getBlockAt(x, getHighestBlockYAt(x, z), z); }
    @Override public void strikeLightning(Location l) { Bridge.dispatchConsole("summon lightning_bolt " + l.getX() + " " + l.getY() + " " + l.getZ()); }
    @Override public void setStorm(boolean storm) { Bridge.dispatchConsole(storm ? "weather rain" : "weather clear"); }

    static final class RimeBlock implements Block {
        final int x, y, z;
        RimeBlock(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
        @Override public Material getType() {
            String n = Bridge.getBlock(x, y, z);
            Material m = n == null ? null : Material.matchMaterial(n);
            return m == null ? Material.AIR : m;
        }
        @Override public void setType(Material type) { Bridge.setBlock(x, y, z, type.name().toLowerCase(java.util.Locale.ROOT)); }
        @Override public int getX() { return x; }
        @Override public int getY() { return y; }
        @Override public int getZ() { return z; }
        @Override public World getWorld() { return INSTANCE; }
        @Override public Location getLocation() { return new Location(INSTANCE, x, y, z); }
        @Override public String toString() { return "Block{" + x + "," + y + "," + z + "}"; }
    }
}
