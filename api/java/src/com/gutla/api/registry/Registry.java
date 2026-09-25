// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-25
// ---
package com.gutla.api.registry;

import java.util.HashMap;
import java.util.Map;

public class Registry<T> {
    private final Map<String, T> entries;

    public Registry() {
        this.entries = new HashMap<>();
    }

    public void register(String name, T implementation) {
        entries.put(name, implementation);
    }

    public T resolve(String name) {
        T implementation = entries.get(name);
        if (implementation == null) {
            throw new IllegalStateException("no registry entry for '" + name + "'");
        }
        return implementation;
    }
}
