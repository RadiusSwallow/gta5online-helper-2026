using System;
using System.Collections.Generic;
using System.Linq;

namespace gta5onlinehelper2026;

public static class BuildInfo
{
    public const string Version = "a8ms-94279d";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
