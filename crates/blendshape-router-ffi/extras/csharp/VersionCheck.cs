// Written by hand, a part of every C# package: see Directory.Build.props.
using System;
using System.Reflection;
using System.Runtime.CompilerServices;

namespace BlendshapeRouter;

internal static class VersionCheck
{
    /// <summary>Runs once, before the first use of the library.</summary>
    [ModuleInitializer]
    internal static void Run()
    {
        var attribute = typeof(VersionCheck).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>();
        // After "+" follows the commit.
        var expected = attribute?.InformationalVersion.Split('+')[0];
        string found;
        try
        {
            found = BlendshapeRouterLibrary.Version();
        }
        catch (Exception e) when (e is DllNotFoundException or BadImageFormatException)
        {
            return; // The first real call gives the same error, and there it is easier to understand.
        }
        catch (EntryPointNotFoundException)
        {
            found = "unknown";
        }
        if (found != expected)
        {
            throw new InvalidOperationException(
                $"BlendshapeRouter: the C# part has the version {expected}, the native library {found}. Take both from one package.");
        }
    }
}
