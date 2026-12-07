package org.bukkit.block;

public enum BlockFace {
    DOWN, UP, NORTH, SOUTH, WEST, EAST, SELF;
    public static BlockFace fromIndex(int i) { return i >= 0 && i < 6 ? values()[i] : SELF; }
}
