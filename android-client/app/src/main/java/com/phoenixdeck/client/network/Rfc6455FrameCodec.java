package com.phoenixdeck.client.network;

import java.io.ByteArrayOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.security.SecureRandom;

/**
 * Pure RFC 6455 WebSocket frame codec and handshake helpers compatible with Java 7+ / Android API 19+.
 */
public final class Rfc6455FrameCodec {

    public static final int OPCODE_CONTINUATION = 0x0;
    public static final int OPCODE_TEXT = 0x1;
    public static final int OPCODE_BINARY = 0x2;
    public static final int OPCODE_CLOSE = 0x8;
    public static final int OPCODE_PING = 0x9;
    public static final int OPCODE_PONG = 0xA;

    private static final String WS_GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
    private static final char[] BASE64_ALPHABET =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".toCharArray();

    private Rfc6455FrameCodec() {}

    /** Decoded incoming WebSocket frame. */
    public static final class Frame {
        public final boolean fin;
        public final int opcode;
        public final byte[] payload;

        public Frame(boolean fin, int opcode, byte[] payload) {
            this.fin = fin;
            this.opcode = opcode;
            this.payload = payload;
        }
    }

    /** Encodes a masked client-to-server RFC 6455 frame. */
    public static byte[] encodeClientFrame(int opcode, byte[] payload, SecureRandom rng) {
        byte[] maskKey = new byte[4];
        rng.nextBytes(maskKey);
        return encodeClientFrameWithMask(opcode, payload, maskKey);
    }

    /** Encodes a masked client-to-server RFC 6455 frame with an explicit 4-byte mask (deterministic for tests). */
    public static byte[] encodeClientFrameWithMask(int opcode, byte[] payload, byte[] maskKey) {
        if (maskKey == null || maskKey.length != 4) {
            throw new IllegalArgumentException("Mask key must be exactly 4 bytes");
        }
        int len = payload.length;
        ByteArrayOutputStream out = new ByteArrayOutputStream(len + 14);
        out.write(0x80 | (opcode & 0x0F));

        if (len <= 125) {
            out.write(0x80 | len);
        } else if (len <= 65535) {
            out.write(0x80 | 126);
            out.write((len >>> 8) & 0xFF);
            out.write(len & 0xFF);
        } else {
            out.write(0x80 | 127);
            long longLen = len;
            for (int shift = 56; shift >= 0; shift -= 8) {
                out.write((int) ((longLen >>> shift) & 0xFF));
            }
        }

        out.write(maskKey, 0, 4);
        for (int i = 0; i < len; i++) {
            out.write((payload[i] ^ maskKey[i & 3]) & 0xFF);
        }
        return out.toByteArray();
    }

    /** Reads a single RFC 6455 frame from `in`, unmasking if the MASK bit is set. */
    public static Frame readFrame(InputStream in) throws IOException {
        int b0 = readUnsignedByte(in);
        int b1 = readUnsignedByte(in);

        boolean fin = (b0 & 0x80) != 0;
        int opcode = b0 & 0x0F;
        boolean masked = (b1 & 0x80) != 0;
        long payloadLen = b1 & 0x7F;

        if (payloadLen == 126) {
            payloadLen = (readUnsignedByte(in) << 8) | readUnsignedByte(in);
        } else if (payloadLen == 127) {
            payloadLen = 0;
            for (int i = 0; i < 8; i++) {
                payloadLen = (payloadLen << 8) | readUnsignedByte(in);
            }
        }

        if (payloadLen < 0 || payloadLen > 4 * 1024 * 1024) {
            throw new IOException("Unsupported WebSocket frame length: " + payloadLen);
        }

        byte[] maskKey = null;
        if (masked) {
            maskKey = new byte[4];
            readFully(in, maskKey);
        }

        byte[] payload = new byte[(int) payloadLen];
        readFully(in, payload);
        if (masked) {
            for (int i = 0; i < payload.length; i++) {
                payload[i] = (byte) (payload[i] ^ maskKey[i & 3]);
            }
        }
        return new Frame(fin, opcode, payload);
    }

    /** Computes the RFC 6455 `Sec-WebSocket-Accept` value for a client `Sec-WebSocket-Key`. */
    public static String computeAcceptKey(String secWebSocketKey) {
        try {
            MessageDigest sha1 = MessageDigest.getInstance("SHA-1");
            byte[] digest = sha1.digest((secWebSocketKey.trim() + WS_GUID).getBytes(StandardCharsets.UTF_8));
            return encodeBase64(digest);
        } catch (NoSuchAlgorithmException e) {
            throw new IllegalStateException("SHA-1 unavailable", e);
        }
    }

    /** Generates a 16-byte random Base64 `Sec-WebSocket-Key`. */
    public static String generateWebSocketKey(SecureRandom rng) {
        byte[] nonce = new byte[16];
        rng.nextBytes(nonce);
        return encodeBase64(nonce);
    }

    /** Minimal RFC 4648 Base64 encoder avoiding `java.util.Base64` (API 26+). */
    public static String encodeBase64(byte[] data) {
        StringBuilder sb = new StringBuilder(((data.length + 2) / 3) * 4);
        for (int i = 0; i < data.length; i += 3) {
            int b0 = data[i] & 0xFF;
            int b1 = (i + 1 < data.length) ? (data[i + 1] & 0xFF) : -1;
            int b2 = (i + 2 < data.length) ? (data[i + 2] & 0xFF) : -1;

            sb.append(BASE64_ALPHABET[b0 >>> 2]);
            sb.append(BASE64_ALPHABET[((b0 & 0x03) << 4) | (b1 >= 0 ? (b1 >>> 4) : 0)]);
            sb.append(b1 >= 0 ? BASE64_ALPHABET[((b1 & 0x0F) << 2) | (b2 >= 0 ? (b2 >>> 6) : 0)] : '=');
            sb.append(b2 >= 0 ? BASE64_ALPHABET[b2 & 0x3F] : '=');
        }
        return sb.toString();
    }

    private static int readUnsignedByte(InputStream in) throws IOException {
        int val = in.read();
        if (val < 0) {
            throw new EOFException("Unexpected end of WebSocket stream");
        }
        return val;
    }

    private static void readFully(InputStream in, byte[] dst) throws IOException {
        int offset = 0;
        while (offset < dst.length) {
            int read = in.read(dst, offset, dst.length - offset);
            if (read < 0) {
                throw new EOFException("Unexpected EOF while reading WebSocket frame");
            }
            offset += read;
        }
    }
}
