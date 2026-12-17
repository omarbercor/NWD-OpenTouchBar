package com.phoenixdeck.client.ui.input;

import java.util.List;

/**
 * Abstraction for streaming low-latency mouse and keyboard events to the Windows daemon.
 */
public interface RemoteInputSender {
    void sendMouseMove(int dx, int dy);
    void sendMouseButton(String button, String event);
    void sendMouseScroll(int dx, int dy);
    void sendTextInput(String text);
    void sendKeyInput(String key, List<String> modifiers);
}
