package com.example.hello;

import org.bukkit.Bukkit;
import org.bukkit.ChatColor;
import org.bukkit.GameMode;
import org.bukkit.Location;
import org.bukkit.Material;
import org.bukkit.command.Command;
import org.bukkit.command.CommandSender;
import org.bukkit.entity.Entity;
import org.bukkit.entity.EntityType;
import org.bukkit.entity.LivingEntity;
import org.bukkit.entity.Player;
import org.bukkit.event.block.Action;
import org.bukkit.event.entity.EntityDamageByEntityEvent;
import org.bukkit.event.entity.EntityDeathEvent;
import org.bukkit.event.entity.PlayerDeathEvent;
import org.bukkit.event.player.PlayerDropItemEvent;
import org.bukkit.event.player.PlayerInteractEvent;
import org.bukkit.event.player.PlayerRespawnEvent;
import org.bukkit.event.player.PlayerToggleSneakEvent;
import org.bukkit.event.EventHandler;
import org.bukkit.event.EventPriority;
import org.bukkit.event.Listener;
import org.bukkit.event.block.BlockBreakEvent;
import org.bukkit.event.block.BlockPlaceEvent;
import org.bukkit.event.player.AsyncPlayerChatEvent;
import org.bukkit.event.player.PlayerJoinEvent;
import org.bukkit.event.player.PlayerQuitEvent;
import org.bukkit.inventory.ItemStack;
import org.bukkit.plugin.java.JavaPlugin;
import org.bukkit.scheduler.BukkitRunnable;

public class HelloRime extends JavaPlugin implements Listener {
    private int ticks;

    @Override public void onEnable() {
        saveDefaultConfig();
        getServer().getPluginManager().registerEvents(this, this);
        getCommand("hello").setExecutor(this);
        new BukkitRunnable() { @Override public void run() { ticks++; } }.runTaskTimer(this, 1, 1);
        Bukkit.getScheduler().runTaskLater(this, () -> getLogger().info("one second after enable, ticks=" + ticks), 20);
        getLogger().info("HelloRime enabled on " + Bukkit.getVersion() + ", protect=" + getConfig().getString("protect"));
    }

    @Override public void onDisable() { getLogger().info("HelloRime disabled"); }

    @EventHandler public void onJoin(PlayerJoinEvent e) {
        e.setJoinMessage(ChatColor.GOLD + "+ " + e.getPlayer().getName());
        String g = getConfig().getString("greeting", "hi").replace("%name%", e.getPlayer().getName());
        e.getPlayer().sendMessage(ChatColor.translateAlternateColorCodes('&', g));
    }

    @EventHandler public void onQuit(PlayerQuitEvent e) { e.setQuitMessage(ChatColor.GRAY + "- " + e.getPlayer().getName()); }

    @EventHandler(priority = EventPriority.HIGH, ignoreCancelled = true)
    public void onChat(AsyncPlayerChatEvent e) {
        for (String w : getConfig().getStringList("blocked-words"))
            if (e.getMessage().toLowerCase().contains(w)) { e.setCancelled(true); e.getPlayer().sendMessage(ChatColor.RED + "Watch your language!"); return; }
        e.setFormat(ChatColor.AQUA + "[%1$s]" + ChatColor.RESET + " %2$s");
    }

    @EventHandler public void onBreak(BlockBreakEvent e) {
        Material m = Material.matchMaterial(getConfig().getString("protect"));
        if (e.getBlock().getType() == m) { e.setCancelled(true); e.getPlayer().sendMessage(ChatColor.RED + "That block is protected"); }
    }

    @EventHandler public void onPlace(BlockPlaceEvent e) {
        if (e.getPlacedType() == Material.TNT) { e.setCancelled(true); e.getPlayer().sendMessage(ChatColor.RED + "No TNT here"); }
    }

    @EventHandler public void onDrop(PlayerDropItemEvent e) {
        if (e.getItemDrop().getItemStack().getType() == Material.DIRT) { e.setCancelled(true); e.getPlayer().sendMessage("No dropping dirt"); }
    }

    @EventHandler public void onInteract(PlayerInteractEvent e) {
        if (e.getAction() == Action.RIGHT_CLICK_BLOCK && e.getClickedBlock().getType() == Material.GOLD_BLOCK) e.getPlayer().sendMessage("You touched gold (" + e.getBlockFace() + ")");
    }

    @EventHandler public void onHit(EntityDamageByEntityEvent e) {
        if (e.getDamager() instanceof Player && e.getEntity().getType() == EntityType.COW) {
            e.setDamage(e.getDamage() * 2);
            ((Player) e.getDamager()).sendMessage("Cow hit for " + e.getDamage() + " (" + e.getCause() + ")");
        }
    }

    @EventHandler public void onMobDeath(EntityDeathEvent e) {
        if (!(e instanceof PlayerDeathEvent)) Bukkit.broadcastMessage("A " + e.getEntityType() + " died");
    }

    @EventHandler public void onDeath(PlayerDeathEvent e) { e.setDeathMessage(e.getEntity().getName() + " met their end"); }

    @EventHandler public void onRespawn(PlayerRespawnEvent e) { e.getPlayer().sendMessage("respawning"); }

    @EventHandler public void onSneak(PlayerToggleSneakEvent e) { if (e.isSneaking()) e.getPlayer().sendMessage("sneaky"); }

    @Override public boolean onCommand(CommandSender sender, Command cmd, String label, String[] args) {
        if (cmd.getName().equals("secret")) { sender.sendMessage("the secret is 42"); return true; }
        if (!(sender instanceof Player)) { sender.sendMessage("players only"); return true; }
        Player p = (Player) sender;
        if (args.length == 0) { p.sendMessage("Hello, " + p.getName() + "! You are in " + p.getGameMode() + " at " + p.getLocation().getBlockY()); return true; }
        switch (args[0]) {
            case "give": p.getInventory().addItem(new ItemStack(Material.DIAMOND, 3)); p.sendMessage("gave 3 diamonds"); return true;
            case "tp": { Location l = p.getLocation(); l.add(0, 10, 0); p.teleport(l); p.sendMessage("up you go"); return true; }
            case "time": p.getWorld().setTime(13000); p.sendMessage("time=" + p.getWorld().getTime()); return true;
            case "ticks": p.sendMessage("ticks=" + ticks); return true;
            case "block": { Location l = p.getLocation(); l.add(2, 0, 0); l.getBlock().setType(Material.GOLD_BLOCK); p.sendMessage("placed gold at " + l.getBlockX() + " " + l.getBlockY() + " " + l.getBlockZ() + " -> " + l.getBlock().getType()); return true; }
            case "creative": p.setGameMode(GameMode.CREATIVE); return true;
            case "inv": {
                p.getInventory().setItem(4, new ItemStack(Material.STONE, 5));
                p.getInventory().setHelmet(new ItemStack(Material.IRON_HELMET));
                p.getInventory().setItem(5, new ItemStack(Material.DIRT, 2));
                p.sendMessage("slot4=" + p.getInventory().getItem(4) + " helmet=" + p.getInventory().getHelmet() + " hasStone=" + p.getInventory().contains(Material.STONE, 5));
                return true;
            }
            case "mob": {
                Location l = p.getLocation().add(2, 0, 0);
                Entity cow = p.getWorld().spawnEntity(l, EntityType.COW);
                LivingEntity le = (LivingEntity) cow;
                le.setHealth(4);
                long cows = p.getWorld().getLivingEntities().stream().filter(e -> e.getType() == EntityType.COW).count();
                p.sendMessage("spawned " + cow.getType() + " id=" + cow.getEntityId() + " hp=" + le.getHealth() + " cows=" + cows);
                return true;
            }
            case "food": p.setFoodLevel(7); p.sendMessage("food=" + p.getFoodLevel() + " level=" + p.getLevel()); return true;
            case "title": p.sendTitle("Hi", "there"); return true;
            default: return false;
        }
    }
}
