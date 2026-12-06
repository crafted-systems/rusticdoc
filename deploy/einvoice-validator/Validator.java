// An EN 16931 validator for rusticdoc to call, built on Mustang
// (https://www.mustangproject.org/). It answers as the KoSIT validator's
// daemon does: POST a document as the request body, and get 200 when it
// passes or 406 when it fails, with Mustang's XML report as the body.
//
// It checks CII and UBL invoices, Order-X orders and hybrid PDFs (send
// those with Content-Type: application/pdf). GET /health answers 200.
//
// Settings, from the environment:
//   PORT       where it listens, 8080 by default
//   THREADS    documents checked at once, 2 by default
//   MAX_BYTES  the largest document accepted, 32 MiB by default

import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.Executors;
import org.mustangproject.validator.ZUGFeRDValidator;

public final class Validator {
    private static final int MAX_BYTES = intFromEnv("MAX_BYTES", 32 * 1024 * 1024);

    public static void main(String[] args) throws IOException {
        int port = intFromEnv("PORT", 8080);
        int threads = intFromEnv("THREADS", 2);
        // No parse may fetch an external DTD or entity, whatever a document
        // or the XML inside a PDF declares. Schemas still load from the jar.
        System.setProperty("javax.xml.accessExternalDTD", "");
        HttpServer server = HttpServer.create(new InetSocketAddress(port), 0);
        server.createContext("/health", exchange -> reply(exchange, 200, "text/plain", "ok"));
        server.createContext("/", Validator::check);
        server.setExecutor(Executors.newFixedThreadPool(threads));
        server.start();
        System.out.println("EN 16931 validator listening on " + port);
    }

    private static void check(HttpExchange exchange) throws IOException {
        try (exchange) {
            if (!"POST".equals(exchange.getRequestMethod())) {
                reply(exchange, 405, "text/plain", "POST the document");
                return;
            }
            byte[] body = readCapped(exchange.getRequestBody());
            if (body == null) {
                reply(exchange, 413, "text/plain", "the document is larger than " + MAX_BYTES + " bytes");
                return;
            }
            String type = exchange.getRequestHeaders().getFirst("Content-Type");
            boolean pdf = type != null && type.toLowerCase().startsWith("application/pdf");
            if (pdf && !startsWith(body, "%PDF".getBytes(StandardCharsets.US_ASCII))) {
                reply(exchange, 400, "text/plain", "the document sent as a PDF is not one");
                return;
            }
            if (!pdf && contains(body, "<!DOCTYPE".getBytes(StandardCharsets.US_ASCII))) {
                reply(exchange, 400, "text/plain", "invoice XML has no document type declaration; remove it");
                return;
            }
            String report;
            boolean valid;
            try {
                ZUGFeRDValidator validator = new ZUGFeRDValidator();
                validator.disableNotices();
                report = validator.validate(body, pdf ? "document.pdf" : "document.xml");
                valid = validator.wasCompletelyValid();
            } catch (Exception | LinkageError | StackOverflowError e) {
                e.printStackTrace();
                reply(exchange, 500, "text/plain", "the check failed");
                return;
            }
            reply(exchange, valid ? 200 : 406, "application/xml", report);
        }
    }

    private static boolean startsWith(byte[] bytes, byte[] prefix) {
        if (bytes.length < prefix.length) return false;
        for (int i = 0; i < prefix.length; i++) {
            if (bytes[i] != prefix[i]) return false;
        }
        return true;
    }

    private static boolean contains(byte[] haystack, byte[] needle) {
        outer:
        for (int i = 0; i + needle.length <= haystack.length; i++) {
            for (int j = 0; j < needle.length; j++) {
                if (haystack[i + j] != needle[j]) continue outer;
            }
            return true;
        }
        return false;
    }

    /** The whole body, or null past MAX_BYTES. */
    private static byte[] readCapped(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buffer = new byte[64 * 1024];
        int n;
        while ((n = in.read(buffer)) != -1) {
            if (out.size() + n > MAX_BYTES) {
                return null;
            }
            out.write(buffer, 0, n);
        }
        return out.toByteArray();
    }

    private static void reply(HttpExchange exchange, int status, String type, String text) throws IOException {
        byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
        exchange.getResponseHeaders().set("Content-Type", type + "; charset=utf-8");
        exchange.sendResponseHeaders(status, bytes.length);
        try (OutputStream out = exchange.getResponseBody()) {
            out.write(bytes);
        }
    }

    private static int intFromEnv(String name, int fallback) {
        String value = System.getenv(name);
        if (value == null || value.isBlank()) {
            return fallback;
        }
        try {
            return Integer.parseInt(value.trim());
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException(name + " must be a number, not '" + value + "'");
        }
    }
}
