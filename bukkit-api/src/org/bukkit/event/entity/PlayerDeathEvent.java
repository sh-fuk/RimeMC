package org.bukkit.event.entity;

import java.util.List;

import org.bukkit.entity.Player;
import org.bukkit.inventory.ItemStack;

public class PlayerDeathEvent extends EntityDeathEvent {
    private String deathMessage;
    public PlayerDeathEvent(Player player, List<ItemStack> drops, int exp, String deathMessage) { super(player, drops, exp); this.deathMessage = deathMessage; }
    @Override public Player getEntity() { return (Player) entity; }
    public String getDeathMessage() { return deathMessage; }
    public void setDeathMessage(String m) { deathMessage = m; }
}
