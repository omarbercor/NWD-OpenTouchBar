package com.phoenixdeck.client.network;

import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;

/**
 * Lightweight RFC 6455 WebSocket client built directly on {@link Socket} for Android API 19+.
 */
public final class Rfc6455WebSocketClient {

    /** Callback interface invoked on the socket reader thread. */
    public interface Listener {
        void onOpen();
        void onTextMessage(String text);
        void onClosed(String reason);
    }

    private static final int CONNECT_TIMEOUT_MS = 3000;
    private static final int READ_TIMEOUT_MS = 10_000;

    private final String host;
    private final int port;
    private final String path;
    private final Listener listener;
    private final SecureRandom rng = new SecureRandom();
    private final Object writeLock = new Object();

    private volatile Socket socket;
    private volatile OutputStream outputStream;
    private volatile boolean closed;

    public Rfc6455WebSocketClient(String host, int port, String path, Listener listener) {
        this.host = host;
        this.port = port;
        this.path = path;
        this.listener = listener;
    }

    /** Connects, performs the RFC 6455 handshake, and blocks reading frames until closed. */
    public void connectAndListen() {
        String closeReason = "Disconnected";
        try {
            Socket sock = new Socket();
            sock.connect(new InetSocketAddress(host, port), CONNECT_TIMEOUT_MS);
            sock.setSoTimeout(READ_TIMEOUT_MS);
            sock.setTcpNoDelay(true);
            this.socket = sock;

            InputStream in = sock.getInputStream();
            OutputStream out = sock.getOutputStream();
            this.outputStream = out;

            Rfc6455Handshake.perform(in, out, host, port, path, rng);
            listener.onOpen();
            readLoop(in);
        } catch (EOFException e) {
            closeReason = "Connection closed by daemon";
        } catch (IOException e) {
            closeReason = e.getMessage() != null ? e.getMessage() : "I/O error";
        } finally {
            closeQuietly();
            listener.onClosed(closeReason);
        }
    }

    /** Sends a UTF-8 text frame to the daemon. */
    public boolean sendText(String text) {
        return sendFrame(Rfc6455FrameCodec.OPCODE_TEXT, text.getBytes(StandardCharsets.UTF_8));
    }

    /** Closes the underlying socket cleanly off the calling thread (safe from UI thread). */
    public void close() {
        if (!closed) {
            closed = true;
            Thread t = new Thread(() -> {
                sendFrame(Rfc6455FrameCodec.OPCODE_CLOSE, new byte[0]);
                closeQuietly();
            }, "ws-close");
            t.setDaemon(true);
            t.start();
        }
    }

    private void readLoop(InputStream in) throws IOException {
        ByteArrayOutputStream fragmentBuffer = new ByteArrayOutputStream();
        while (!closed) {
            Rfc6455FrameCodec.Frame frame = Rfc6455FrameCodec.readFrame(in);
            switch (frame.opcode) {
                case Rfc6455FrameCodec.OPCODE_TEXT:
                    if (frame.fin && fragmentBuffer.size() == 0) {
                        listener.onTextMessage(new String(frame.payload, StandardCharsets.UTF_8));
                    } else {
                        fragmentBuffer.write(frame.payload);
                        if (frame.fin) {
                            String full = new String(fragmentBuffer.toByteArray(), StandardCharsets.UTF_8);
                            fragmentBuffer.reset();
                            listener.onTextMessage(full);
                        }
                    }
                    break;
                case Rfc6455FrameCodec.OPCODE_CONTINUATION:
                    fragmentBuffer.write(frame.payload);
                    if (frame.fin) {
                        String full = new String(fragmentBuffer.toByteArray(), StandardCharsets.UTF_8);
                        fragmentBuffer.reset();
                        listener.onTextMessage(full);
                    }
                    break;
                case Rfc6455FrameCodec.OPCODE_PING:
                    sendFrame(Rfc6455FrameCodec.OPCODE_PONG, frame.payload);
                    break;
                case Rfc6455FrameCodec.OPCODE_CLOSE:
                    return;
                default:
                    break;
            }
        }
    }

    private boolean sendFrame(int opcode, byte[] payload) {
        OutputStream out = this.outputStream;
        if (out == null) {
            return false;
        }
        byte[] encoded = Rfc6455FrameCodec.encodeClientFrame(opcode, payload, rng);
        synchronized (writeLock) {
            try {
                out.write(encoded);
                out.flush();
                return true;
            } catch (IOException e) {
                return false;
            }
        }
    }

    private void closeQuietly() {
        Socket s = this.socket;
        this.socket = null;
        this.outputStream = null;
        if (s != null) {
            try {
                s.close();
            } catch (IOException ignored) {
            }
        }
    }
}
