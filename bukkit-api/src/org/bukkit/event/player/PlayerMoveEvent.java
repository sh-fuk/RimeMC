package org.bukkit.event.player;

import org.bukkit.entity.Player;
import org.bukkit.event.Cancellable;
import org.bukkit.event.HandlerList;
import org.bukkit.Location;

public class PlayerMoveEvent extends PlayerEvent implements Cancellable {
    private static final HandlerList handlers = new HandlerList();
    private Location from, to;
    public PlayerMoveEvent(Player player, Location from, Location to) { super(player); this.from = from; this.to = to; }
    public Location getFrom() { return from; }
    public void setFrom(Location l) { from = l; }
    public Location getTo() { return to; }
    public void setTo(Location l) { to = l; }
    private boolean cancel;
    @Override public boolean isCancelled() { return cancel; }
    @Override public void setCancelled(boolean c) { cancel = c; }

    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }
}
