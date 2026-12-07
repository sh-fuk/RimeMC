package org.bukkit.entity;

import org.bukkit.Location;
import org.bukkit.OfflinePlayer;

public interface Player extends HumanEntity, OfflinePlayer {
    String getDisplayName();
    void setDisplayName(String name);
    void kickPlayer(String message);
    boolean performCommand(String command);
    void chat(String msg);
    int getFoodLevel();
    void setFoodLevel(int food);
    int getLevel();
    void setLevel(int level);
    float getExp();
    int getTotalExperience();
    void giveExp(int amount);
    void sendTitle(String title, String subtitle);
    void sendTitle(String title, String subtitle, int fadeIn, int stay, int fadeOut);
    void playSound(Location location, String sound, float volume, float pitch);
    boolean isSneaking();
}
