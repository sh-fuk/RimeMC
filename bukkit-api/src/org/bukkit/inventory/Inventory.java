package org.bukkit.inventory;

import java.util.HashMap;

import org.bukkit.Material;

public interface Inventory {
    int getSize();
    ItemStack getItem(int index);
    void setItem(int index, ItemStack item);
    ItemStack[] getContents();
    void setContents(ItemStack[] items);
    void clear();
    void clear(int index);
    boolean contains(Material material);
    boolean contains(Material material, int amount);
    int first(Material material);
    int firstEmpty();
    void remove(Material material);
    HashMap<Integer, ItemStack> addItem(ItemStack... items);
}
