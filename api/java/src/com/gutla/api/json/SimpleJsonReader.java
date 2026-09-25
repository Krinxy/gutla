// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.json;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class SimpleJsonReader {
    private String text;
    private int position;

    public Object parse(String jsonText) {
        this.text = jsonText;
        this.position = 0;
        return parseValue();
    }

    private Object parseValue() {
        skipWhitespace();
        char current = text.charAt(position);
        if (current == '{') {
            return parseObject();
        }
        if (current == '[') {
            return parseArray();
        }
        if (current == '"') {
            return parseString();
        }
        if (current == 't' || current == 'f') {
            return parseBoolean();
        }
        if (current == 'n') {
            position += 4;
            return null;
        }
        return parseNumber();
    }

    private Map<String, Object> parseObject() {
        Map<String, Object> result = new LinkedHashMap<>();
        position++;
        skipWhitespace();
        if (peek() == '}') {
            position++;
            return result;
        }
        while (true) {
            skipWhitespace();
            String key = parseString();
            skipWhitespace();
            position++;
            Object value = parseValue();
            result.put(key, value);
            skipWhitespace();
            char next = text.charAt(position);
            position++;
            if (next == '}') {
                break;
            }
        }
        return result;
    }

    private List<Object> parseArray() {
        List<Object> result = new ArrayList<>();
        position++;
        skipWhitespace();
        if (peek() == ']') {
            position++;
            return result;
        }
        while (true) {
            Object value = parseValue();
            result.add(value);
            skipWhitespace();
            char next = text.charAt(position);
            position++;
            if (next == ']') {
                break;
            }
        }
        return result;
    }

    private String parseString() {
        position++;
        StringBuilder builder = new StringBuilder();
        while (true) {
            char current = text.charAt(position);
            position++;
            if (current == '"') {
                break;
            }
            if (current == '\\') {
                char escaped = text.charAt(position);
                position++;
                switch (escaped) {
                    case '"' -> builder.append('"');
                    case '\\' -> builder.append('\\');
                    case '/' -> builder.append('/');
                    case 'n' -> builder.append('\n');
                    case 't' -> builder.append('\t');
                    case 'r' -> builder.append('\r');
                    case 'b' -> builder.append('\b');
                    case 'f' -> builder.append('\f');
                    case 'u' -> {
                        String hex = text.substring(position, position + 4);
                        builder.append((char) Integer.parseInt(hex, 16));
                        position += 4;
                    }
                    default -> builder.append(escaped);
                }
            } else {
                builder.append(current);
            }
        }
        return builder.toString();
    }

    private Boolean parseBoolean() {
        if (text.startsWith("true", position)) {
            position += 4;
            return Boolean.TRUE;
        }
        position += 5;
        return Boolean.FALSE;
    }

    private Double parseNumber() {
        int start = position;
        while (position < text.length() && "-+.eE0123456789".indexOf(text.charAt(position)) >= 0) {
            position++;
        }
        return Double.parseDouble(text.substring(start, position));
    }

    private void skipWhitespace() {
        while (position < text.length() && Character.isWhitespace(text.charAt(position))) {
            position++;
        }
    }

    private char peek() {
        return text.charAt(position);
    }
}
