package dev.rime.bukkit;

import java.util.HashMap;
import java.util.Locale;

import org.bukkit.Material;
import org.bukkit.inventory.ItemStack;
import org.bukkit.inventory.PlayerInventory;

/** Bukkit slots (0-8 hotbar, 9-35 main, 36-39 boots..helmet, 40 off hand) over the server's player menu slots. */
final class RimeInventory implements PlayerInventory {
    private static final int SIZE = 41;
    private final String player;

    RimeInventory(String player) { this.player = player; }

    static int menuSlot(int i) {
        if (i >= 0 && i < 9) return 36 + i;
        if (i < 36) return i;
        if (i < 40) return 44 - i;
        if (i == 40) return 45;
        throw new IndexOutOfBoundsException("slot " + i);
    }

    static ItemStack parse(String s) {
        if (s == null || s.isEmpty()) return null;
        int sp = s.indexOf(' ');
        Material m = Material.matchMaterial(s.substring(0, sp));
        return m == null ? null : new ItemStack(m, Integer.parseInt(s.substring(sp + 1)));
    }

    private static String name(Material m) { return m.name().toLowerCase(Locale.ROOT); }

    @Override public int getSize() { return SIZE; }
    @Override public ItemStack getItem(int index) {
        String[] inv = Bridge.inventory(player);
        return inv.length == 0 ? null : parse(inv[menuSlot(index)]);
    }
    @Override public void setItem(int index, ItemStack item) {
        if (item == null || item.getType() == Material.AIR || item.getAmount() <= 0) Bridge.setSlot(player, menuSlot(index), "", 0);
        else Bridge.setSlot(player, menuSlot(index), name(item.getType()), item.getAmount());
    }
    @Override public ItemStack[] getContents() {
        String[] inv = Bridge.inventory(player);
        ItemStack[] out = new ItemStack[SIZE];
        if (inv.length == 0) return out;
        for (int i = 0; i < SIZE; i++) out[i] = parse(inv[menuSlot(i)]);
        return out;
    }
    @Override public void setContents(ItemStack[] items) { for (int i = 0; i < SIZE; i++) setItem(i, items != null && i < items.length ? items[i] : null); }
    @Override public void clear() { for (int i = 0; i < SIZE; i++) clear(i); }
    @Override public void clear(int index) { setItem(index, null); }
    @Override public boolean contains(Material m) { return first(m) >= 0; }
    @Override public boolean contains(Material m, int amount) {
        int n = 0;
        for (ItemStack s : getContents()) if (s != null && s.getType() == m) n += s.getAmount();
        return n >= amount;
    }
    @Override public int first(Material m) {
        ItemStack[] c = getContents();
        for (int i = 0; i < c.length; i++) if (c[i] != null && c[i].getType() == m) return i;
        return -1;
    }
    @Override public int firstEmpty() {
        ItemStack[] c = getContents();
        for (int i = 0; i < 36; i++) if (c[i] == null) return i;
        return -1;
    }
    @Override public void remove(Material m) {
        ItemStack[] c = getContents();
        for (int i = 0; i < c.length; i++) if (c[i] != null && c[i].getType() == m) clear(i);
    }
    @Override public HashMap<Integer, ItemStack> addItem(ItemStack... items) {
        HashMap<Integer, ItemStack> left = new HashMap<>();
        for (int i = 0; i < items.length; i++) {
            ItemStack s = items[i];
            if (s == null) continue;
            if (!Bridge.giveItem(player, name(s.getType()), s.getAmount())) left.put(i, s);
        }
        return left;
    }
    @Override public int getHeldItemSlot() { return Bridge.heldSlot(player); }
    @Override public ItemStack getItemInMainHand() { return getItem(getHeldItemSlot()); }
    @Override public void setItemInMainHand(ItemStack item) { setItem(getHeldItemSlot(), item); }
    @Override public ItemStack getItemInOffHand() { return getItem(40); }
    @Override public void setItemInOffHand(ItemStack item) { setItem(40, item); }
    @Override public ItemStack getBoots() { return getItem(36); }
    @Override public ItemStack getLeggings() { return getItem(37); }
    @Override public ItemStack getChestplate() { return getItem(38); }
    @Override public ItemStack getHelmet() { return getItem(39); }
    @Override public void setBoots(ItemStack i) { setItem(36, i); }
    @Override public void setLeggings(ItemStack i) { setItem(37, i); }
    @Override public void setChestplate(ItemStack i) { setItem(38, i); }
    @Override public void setHelmet(ItemStack i) { setItem(39, i); }
    @Override public ItemStack[] getArmorContents() { return new ItemStack[] { getBoots(), getLeggings(), getChestplate(), getHelmet() }; }
}
