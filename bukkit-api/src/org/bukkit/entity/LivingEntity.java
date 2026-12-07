package org.bukkit.entity;

public interface LivingEntity extends Entity {
    double getHealth();
    void setHealth(double health);
    double getMaxHealth();
    void damage(double amount);
}
