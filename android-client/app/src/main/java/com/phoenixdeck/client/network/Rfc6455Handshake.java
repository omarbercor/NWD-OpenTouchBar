package com.phoenixdeck.client.network;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.SecureRandom;
import java.util.Locale;

/**
 * Performs the RFC 6455 HTTP Upgrade request and Sec-WebSocket-Accept verification.
 */
final class Rfc6455Handshake {

    private Rfc6455Handshake() {}

    static void perform(
            InputStream in, OutputStream out, String host, int port, String path, SecureRandom rng) throws IOException {
        String key = Rfc6455FrameCodec.generateWebSocketKey(rng);
        String expectedAccept = Rfc6455FrameCodec.computeAcceptKey(key);

        String request = "GET " + path + " HTTP/1.1\r\n"
                + "Host: " + host + ":" + port + "\r\n"
                + "Upgrade: websocket\r\n"
                + "Connection: Upgrade\r\n"
                + "Sec-WebSocket-Key: " + key + "\r\n"
                + "Sec-WebSocket-Version: 13\r\n\r\n";
        out.write(request.getBytes(StandardCharsets.US_ASCII));
        out.flush();

        // Read HTTP response byte-by-byte so no initial WebSocket frames are buffered away.
        String statusLine = readHttpLine(in);
        if (statusLine == null || !statusLine.contains(" 101 ")) {
            throw new IOException("Handshake rejected: " + statusLine);
        }

        String acceptHeader = null;
        while (true) {
            String line = readHttpLine(in);
            if (line == null || line.isEmpty()) break;
            int colon = line.indexOf(':');
            if (colon > 0) {
                String name = line.substring(0, colon).trim().toLowerCase(Locale.US);
                if ("sec-websocket-accept".equals(name)) {
                    acceptHeader = line.substring(colon + 1).trim();
                }
            }
        }
        if (!expectedAccept.equals(acceptHeader)) {
            throw new IOException("Invalid Sec-WebSocket-Accept header");
        }
    }

    private static String readHttpLine(InputStream in) throws IOException {
        ByteArrayOutputStream line = new ByteArrayOutputStream(128);
        int prev = -1;
        while (true) {
            int b = in.read();
            if (b < 0) {
                return line.size() == 0 ? null : new String(line.toByteArray(), StandardCharsets.US_ASCII);
            }
            if (b == '\n') {
                byte[] bytes = line.toByteArray();
                int end = (prev == '\r' && bytes.length > 0) ? bytes.length - 1 : bytes.length;
                return new String(bytes, 0, end, StandardCharsets.US_ASCII);
            }
            line.write(b);
            prev = b;
        }
    }
}
