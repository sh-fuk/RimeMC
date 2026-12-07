package org.bukkit;

import java.util.List;

import org.bukkit.block.Block;
import org.bukkit.entity.Entity;
import org.bukkit.entity.EntityType;
import org.bukkit.entity.Item;
import org.bukkit.entity.LivingEntity;
import org.bukkit.entity.Player;
import org.bukkit.inventory.ItemStack;

public interface World {
    String getName();
    Block getBlockAt(int x, int y, int z);
    Block getBlockAt(Location location);
    long getTime();
    void setTime(long time);
    long getFullTime();
    List<Player> getPlayers();
    Location getSpawnLocation();
    List<Entity> getEntities();
    List<LivingEntity> getLivingEntities();
    Entity spawnEntity(Location location, EntityType type);
    Item dropItem(Location location, ItemStack item);
    Item dropItemNaturally(Location location, ItemStack item);
    int getHighestBlockYAt(int x, int z);
    Block getHighestBlockAt(int x, int z);
    void strikeLightning(Location location);
    void setStorm(boolean storm);
}
