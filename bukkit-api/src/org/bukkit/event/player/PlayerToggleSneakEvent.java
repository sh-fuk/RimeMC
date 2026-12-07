package org.bukkit.event.player;

import org.bukkit.entity.Player;
import org.bukkit.event.Cancellable;
import org.bukkit.event.HandlerList;

public class PlayerToggleSneakEvent extends PlayerEvent implements Cancellable {
    private static final HandlerList handlers = new HandlerList();
    private final boolean sneaking;
    public PlayerToggleSneakEvent(Player who, boolean sneaking) { super(who); this.sneaking = sneaking; }
    public boolean isSneaking() { return sneaking; }
    private boolean cancel;
    @Override public boolean isCancelled() { return cancel; }
    @Override public void setCancelled(boolean c) { cancel = c; }

    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }
}
