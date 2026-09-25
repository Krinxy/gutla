package com.gutla.api;

public class Main {
    public static void main(String[] args) throws Exception {
        Settings settings = new Settings();
        Application application = new Application(settings);
        application.run();
    }
}
