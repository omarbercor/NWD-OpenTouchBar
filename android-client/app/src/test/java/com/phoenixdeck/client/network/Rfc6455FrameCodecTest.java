package com.phoenixdeck.client.network;

import org.junit.Test;

import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

public final class Rfc6455FrameCodecTest {

    @Test
    public void computesOfficialRfc6455AcceptKey() {
        String accept = Rfc6455FrameCodec.computeAcceptKey("dGhlIHNhbXBsZSBub25jZQ==");
        assertEquals("s3pPLMBiTxaQ9kYGzzhZRbK+xOo=", accept);
    }

    @Test
    public void encodesAndReadsShortClientMaskedFrame() throws Exception {
        byte[] mask = new byte[] {0x12, 0x34, 0x56, 0x78};
        byte[] payload = "{\"type\":\"HELLO\"}".getBytes(StandardCharsets.UTF_8);

        byte[] encoded = Rfc6455FrameCodec.encodeClientFrameWithMask(
                Rfc6455FrameCodec.OPCODE_TEXT, payload, mask);

        Rfc6455FrameCodec.Frame decoded = Rfc6455FrameCodec.readFrame(new ByteArrayInputStream(encoded));
        assertTrue(decoded.fin);
        assertEquals(Rfc6455FrameCodec.OPCODE_TEXT, decoded.opcode);
        assertArrayEquals(payload, decoded.payload);
    }

    @Test
    public void encodesAndReadsMedium16BitClientMaskedFrame() throws Exception {
        byte[] mask = new byte[] {(byte) 0xAA, 0x11, 0x22, 0x33};
        byte[] payload = new byte[300];
        Arrays.fill(payload, (byte) 'X');

        byte[] encoded = Rfc6455FrameCodec.encodeClientFrameWithMask(
                Rfc6455FrameCodec.OPCODE_TEXT, payload, mask);
        assertEquals(126, encoded[1] & 0x7F);

        Rfc6455FrameCodec.Frame decoded = Rfc6455FrameCodec.readFrame(new ByteArrayInputStream(encoded));
        assertEquals(Rfc6455FrameCodec.OPCODE_TEXT, decoded.opcode);
        assertArrayEquals(payload, decoded.payload);
    }

    @Test
    public void readsUnmaskedServerTextPingAndCloseFrames() throws Exception {
        byte[] textPayload = "ok".getBytes(StandardCharsets.UTF_8);
        byte[] raw = new byte[] {
                (byte) 0x81, 0x02, textPayload[0], textPayload[1],
                (byte) 0x89, 0x01, 0x42,
                (byte) 0x88, 0x00
        };

        ByteArrayInputStream in = new ByteArrayInputStream(raw);
        Rfc6455FrameCodec.Frame text = Rfc6455FrameCodec.readFrame(in);
        assertEquals(Rfc6455FrameCodec.OPCODE_TEXT, text.opcode);
        assertEquals("ok", new String(text.payload, StandardCharsets.UTF_8));

        Rfc6455FrameCodec.Frame ping = Rfc6455FrameCodec.readFrame(in);
        assertEquals(Rfc6455FrameCodec.OPCODE_PING, ping.opcode);
        assertArrayEquals(new byte[] {0x42}, ping.payload);

        Rfc6455FrameCodec.Frame close = Rfc6455FrameCodec.readFrame(in);
        assertEquals(Rfc6455FrameCodec.OPCODE_CLOSE, close.opcode);
        assertEquals(0, close.payload.length);
    }
}
