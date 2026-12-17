package com.phoenixdeck.client.model;

/**
 * Dynamic per-item visual state, subtitle, and optional icon override from daemon.
 */
public final class ItemStateModel {
    public final String state;
    public final String subtitle;
    public final String iconOverride;

    public ItemStateModel(String state, String subtitle, String iconOverride) {
        this.state = state != null ? state : "normal";
        this.subtitle = subtitle != null ? subtitle : "";
        this.iconOverride = iconOverride != null ? iconOverride : "";
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof ItemStateModel)) return false;
        ItemStateModel other = (ItemStateModel) o;
        return state.equals(other.state)
                && subtitle.equals(other.subtitle)
                && iconOverride.equals(other.iconOverride);
    }

    @Override
    public int hashCode() {
        int res = state.hashCode();
        res = 31 * res + subtitle.hashCode();
        res = 31 * res + iconOverride.hashCode();
        return res;
    }
}
