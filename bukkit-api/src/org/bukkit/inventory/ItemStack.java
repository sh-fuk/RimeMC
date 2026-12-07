package org.bukkit.inventory;

import java.util.Objects;

import org.bukkit.Material;

public class ItemStack implements Cloneable {
    private Material type;
    private int amount;
    public ItemStack(Material type) { this(type, 1); }
    public ItemStack(Material type, int amount) { this.type = type; this.amount = amount; }
    public ItemStack(ItemStack other) { this(other.type, other.amount); }
    public Material getType() { return type; }
    public void setType(Material t) { type = t; }
    public int getAmount() { return amount; }
    public void setAmount(int a) { amount = a; }
    public int getMaxStackSize() { return 64; }
    public boolean isSimilar(ItemStack o) { return o != null && o.type == type; }
    @Override public boolean equals(Object o) { return o instanceof ItemStack && ((ItemStack) o).type == type && ((ItemStack) o).amount == amount; }
    @Override public int hashCode() { return Objects.hash(type, amount); }
    @Override public ItemStack clone() { try { return (ItemStack) super.clone(); } catch (CloneNotSupportedException e) { throw new Error(e); } }
    @Override public String toString() { return "ItemStack{" + type + " x " + amount + "}"; }
}
