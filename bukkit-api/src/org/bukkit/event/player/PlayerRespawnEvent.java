package org.bukkit.event.player;

import org.bukkit.entity.Player;
import org.bukkit.event.Cancellable;
import org.bukkit.event.HandlerList;
import org.bukkit.Location;

public class PlayerRespawnEvent extends PlayerEvent {
    private static final HandlerList handlers = new HandlerList();
    private Location respawn;
    public PlayerRespawnEvent(Player who, Location respawn) { super(who); this.respawn = respawn; }
    public Location getRespawnLocation() { return respawn; }
    public void setRespawnLocation(Location l) { if (l != null) respawn = l; }

    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }
}
