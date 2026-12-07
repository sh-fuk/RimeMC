package org.bukkit.event.player;

import org.bukkit.entity.Player;
import org.bukkit.event.Cancellable;
import org.bukkit.event.HandlerList;
import org.bukkit.Material;
import org.bukkit.block.Block;
import org.bukkit.block.BlockFace;
import org.bukkit.event.block.Action;
import org.bukkit.inventory.ItemStack;

public class PlayerInteractEvent extends PlayerEvent implements Cancellable {
    private static final HandlerList handlers = new HandlerList();
    private final Action action;
    private final Block block;
    private final BlockFace face;
    private final ItemStack item;
    public PlayerInteractEvent(Player who, Action action, ItemStack item, Block clicked, BlockFace face) { super(who); this.action = action; this.item = item; this.block = clicked; this.face = face; }
    public Action getAction() { return action; }
    public Block getClickedBlock() { return block; }
    public boolean hasBlock() { return block != null; }
    public BlockFace getBlockFace() { return face; }
    public ItemStack getItem() { return item; }
    public boolean hasItem() { return item != null; }
    public Material getMaterial() { return item == null ? Material.AIR : item.getType(); }
    private boolean cancel;
    @Override public boolean isCancelled() { return cancel; }
    @Override public void setCancelled(boolean c) { cancel = c; }

    @Override public HandlerList getHandlers() { return handlers; }
    public static HandlerList getHandlerList() { return handlers; }
}
