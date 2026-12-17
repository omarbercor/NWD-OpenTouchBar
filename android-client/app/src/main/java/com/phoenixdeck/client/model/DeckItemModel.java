package com.phoenixdeck.client.model;

/**
 * Immutable representation of a button, slider, or telemetry item.
 */
public final class DeckItemModel {
    public final String id;
    public final int page;
    public final int row;
    public final int col;
    public final int rowSpan;
    public final int colSpan;
    public final String type;
    public final String label;
    public final String iconName;
    public final String iconActiveName;
    public final String iconAsset;
    public final boolean showLabel;
    public final String actionKind;
    public final String audioTarget;
    public final String audioOperation;
    public final String control;
    public final int min;
    public final int max;

    public DeckItemModel(
            String id,
            int page,
            int row,
            int col,
            int rowSpan,
            int colSpan,
            String type,
            String label,
            String iconName,
            String iconActiveName,
            String iconAsset,
            boolean showLabel,
            String actionKind,
            String audioTarget,
            String audioOperation,
            String control,
            int min,
            int max) {
        this.id = id;
        this.page = Math.max(0, page);
        this.row = row;
        this.col = col;
        this.rowSpan = rowSpan;
        this.colSpan = colSpan;
        this.type = type;
        this.label = label;
        this.iconName = iconName;
        this.iconActiveName = iconActiveName;
        this.iconAsset = iconAsset;
        this.showLabel = showLabel;
        this.actionKind = actionKind;
        this.audioTarget = audioTarget;
        this.audioOperation = audioOperation;
        this.control = control;
        this.min = min;
        this.max = max;
    }
}
