using System;
using System.IO;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

namespace SpiteGrep {
    public sealed class Session : SafeHandleZeroOrMinusOneIsInvalid {
        [StructLayout(LayoutKind.Sequential)]
        private struct Reply {
            public ulong Matches;
            public IntPtr Data;
            public UIntPtr Length;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct Buffer {
            public IntPtr Data;
            public UIntPtr Length;
        }

        private const string Library = "SpiteGrepV1";
        private static readonly object Loader = new object();
        private static string loaded;
        private readonly object gate = new object();
        private readonly byte[] error = new byte[512];

        [DllImport(Library)] private static extern uint sg_abi_version();
        [DllImport(Library)] private static extern int sg_open(
            [MarshalAs(UnmanagedType.LPUTF8Str)] string root, uint workers,
            UIntPtr cache, out IntPtr session, [Out] byte[] error);
        [DllImport(Library)] private static extern int sg_search(
            Session session, [MarshalAs(UnmanagedType.LPUTF8Str)] string pattern,
            uint mode, out Reply result, [Out] byte[] error);
        [DllImport(Library)] private static extern int sg_refresh(Session session, [Out] byte[] error);
        [DllImport(Library)] private static extern void sg_close(IntPtr session);

        [DllImport(Library)] private static extern int sg_search_path(
            [MarshalAs(UnmanagedType.LPUTF8Str)] string path,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string pattern,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string glob, uint flags, uint workers,
            out Buffer result, [Out] byte[] error);
        [DllImport(Library)] private static extern void sg_bytes_free(ref Buffer result);

        public static byte[] SearchPath(string path, string pattern, string glob, uint flags, uint workers) {
            if (loaded == null) throw new InvalidOperationException("Load SpiteGrep first.");
            byte[] message = new byte[512];
            Buffer reply;
            int status = sg_search_path(Validate(path), Validate(pattern),
                String.IsNullOrEmpty(glob) ? null : Validate(glob), flags, workers, out reply, message);
            if (status != 0)
                throw new IOException(System.Text.Encoding.UTF8.GetString(message, 0, Array.IndexOf(message, (byte)0)));
            try {
                int length = checked((int)reply.Length.ToUInt64());
                byte[] result = new byte[length];
                if (length > 0) Marshal.Copy(reply.Data, result, 0, length);
                return result;
            } finally { sg_bytes_free(ref reply); }
        }

        public static void Load(string path) {
            lock (Loader) {
                path = Path.GetFullPath(path);
                if (loaded == null) {
                    IntPtr module = NativeLibrary.Load(path);
                    NativeLibrary.SetDllImportResolver(typeof(Session).Assembly,
                        (name, assembly, search) => name == Library ? module : IntPtr.Zero);
                    loaded = path;
                }
                if (!String.Equals(path, loaded, StringComparison.OrdinalIgnoreCase) || sg_abi_version() != 1)
                    throw new InvalidOperationException("Use a new PowerShell process for a different SpiteGrep DLL.");
            }
        }

        private void Check(int code) {
            if (code != 0)
                throw new IOException(System.Text.Encoding.UTF8.GetString(error, 0, Array.IndexOf(error, (byte)0)));
        }

        private static string Validate(string text) {
            if (text == null || text.Contains('\0')) throw new ArgumentException("Expected a string without NUL.");
            return text;
        }

        public Session(string root, uint workers, ulong cacheBytes) : base(true) {
            if (loaded == null) throw new InvalidOperationException("Load SpiteGrep first.");
            IntPtr result;
            Check(sg_open(Validate(root), workers, (UIntPtr)cacheBytes, out result, error));
            SetHandle(result);
        }

        protected override void Dispose(bool disposing) { lock (gate) { base.Dispose(disposing); } }

        protected override bool ReleaseHandle() {
            lock (gate) { sg_close(handle); }
            return true;
        }

        public void Refresh() {
            lock (gate) { Check(sg_refresh(this, error)); }
        }

        public ulong Count(string pattern) {
            lock (gate) {
                Reply reply;
                Check(sg_search(this, Validate(pattern), 0, out reply, error));
                return reply.Matches;
            }
        }

        public int CopyLines(string pattern, byte[] destination) {
            if (destination == null) throw new ArgumentNullException(nameof(destination));
            lock (gate) {
                Reply reply;
                Check(sg_search(this, Validate(pattern), 1, out reply, error));
                int length = checked((int)reply.Length.ToUInt64());
                if (length > destination.Length) return -length;
                if (length > 0) Marshal.Copy(reply.Data, destination, 0, length);
                GC.KeepAlive(this);
                return length;
            }
        }

        public byte[] Bytes(string pattern) {
            lock (gate) {
                Reply reply;
                Check(sg_search(this, Validate(pattern), 1, out reply, error));
                int length = checked((int)reply.Length.ToUInt64());
                byte[] result = new byte[length];
                if (length > 0) Marshal.Copy(reply.Data, result, 0, length);
                GC.KeepAlive(this);
                return result;
            }
        }
    }
}

namespace SpiteGrep {
    using System.Management.Automation;

    [Cmdlet(VerbsLifecycle.Invoke, "SpiteGrep")]
    [OutputType(typeof(byte[]), typeof(string))]
    public sealed class InvokeSpiteGrepCommand : PSCmdlet {
        [Parameter(Mandatory = true, Position = 0)]
        [AllowEmptyString]
        public string Pattern { get; set; }

        [Parameter(Position = 1)]
        [ValidateNotNullOrEmpty]
        public string Path { get; set; } = ".";

        [Parameter] public string Glob { get; set; }
        [Parameter] [ValidateRange(0, 64)] public int Workers { get; set; }
        [Parameter] public SwitchParameter Count { get; set; }
        [Parameter] public SwitchParameter IgnoreCase { get; set; }
        [Parameter] public SwitchParameter Fixed { get; set; }
        [Parameter] public SwitchParameter LineNumber { get; set; }
        [Parameter] public SwitchParameter Hidden { get; set; }
        [Parameter] public SwitchParameter NoIgnore { get; set; }
        [Parameter] public SwitchParameter Text { get; set; }
        [Parameter] public SwitchParameter Bytes { get; set; }

        protected override void ProcessRecord() {
            ProviderInfo provider;
            PSDriveInfo drive;
            string root = SessionState.Path.GetUnresolvedProviderPathFromPSPath(Path, out provider, out drive);
            if (!String.Equals(provider.Name, "FileSystem", StringComparison.OrdinalIgnoreCase))
                throw new ArgumentException("Expected a filesystem path.");
            uint flags = (Count ? 1u : 0u) | (IgnoreCase ? 2u : 0u) | (Fixed ? 4u : 0u) |
                (LineNumber ? 8u : 0u) | (Hidden ? 16u : 0u) | (NoIgnore ? 32u : 0u) | (Text ? 64u : 0u);
            byte[] data = Session.SearchPath(root, Pattern, Glob, flags, (uint)Workers);
            if (Bytes) WriteObject(data, false);
            else if (data.Length != 0)
                WriteObject(System.Text.Encoding.UTF8.GetString(data, 0, data.Length - 1).Split('\n'), true);
        }
    }
}
