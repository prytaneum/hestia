const TIED_TO_INSTANCE: &[&str] = &[
    "version",
    "resourcePacks",
    "incompatibleResourcePacks",
    "lastServer",
    "skin",
    "soundDevice",
    "fullscreenResolution",
    "overrideWidth",
    "overrideHeight",
    "startedCleanly",
    "tutorialStep",
    "joinedFirstServer",
    "onboardAccessibility",
    "showInventoryAchievementHint",
    "skipRealms32bitWarning",
    "hideBundleTutorial",
    "difficulty",
    "glDebugVerbosity",
    "useNativeTransport",
    "syncChunkWrites",
    "enableWeakAttacks",
    "saturation",
    "fboEnable",
];

const REMOVED_TWITCH_STREAMING: &[&str] = &["stream", "key_key.stream"];

const TIED_TO_MACHINE: &[&str] = &[
    "renderDistance",
    "viewDistance",
    "simulationDistance",
    "entityDistanceScaling",
    "cloudRange",
    "weatherRadius",
    "mipmapLevels",
    "textureFiltering",
    "maxAnisotropyBit",
    "anisotropicFiltering",
    "chunkSectionFadeInTime",
    "fpsLimit",
    "preferredGraphicsBackend",
    "preferDXGIPresent",
    "exclusiveFullscreen",
    "macFullscreenMenuVisibility",
    "advancedOpengl",
    "useVbo",
    "rawMouseInput",
    "touchscreen",
    "ctrlClickEmulatesRightClick",
    "quitShortcuts",
];

pub fn is_shareable(key: &str) -> bool {
    !TIED_TO_INSTANCE.contains(&key)
        && !REMOVED_TWITCH_STREAMING
            .iter()
            .any(|prefix| key.starts_with(prefix))
}

pub fn synced_by_default(key: &str) -> bool {
    !TIED_TO_MACHINE.contains(&key)
}
