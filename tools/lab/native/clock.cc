#include <windows.h>
#include <evntrace.h>
#include <evntcons.h>
#include <cstdio>
#include <cstring>
#include <set>

static std::set<DWORD> wanted;

static void WINAPI event(PEVENT_RECORD e) {
    const auto& h = e->EventHeader;
    if (h.ProviderId.Data1 != 0x3d6fa8d0 || h.EventDescriptor.Opcode != 1 ||
        h.EventDescriptor.Version < 2 || e->UserDataLength < 12) return;
    DWORD pid;
    std::memcpy(&pid, static_cast<const BYTE*>(e->UserData) + 8, sizeof(pid));
    if (wanted.count(pid)) std::printf("%lu,%lld\n", pid, h.TimeStamp.QuadPart);
}

int wmain(int argc, wchar_t** argv) {
    if (argc < 3) return 1;
    for (int i = 2; i < argc; ++i) wanted.insert(wcstoul(argv[i], nullptr, 10));
    EVENT_TRACE_LOGFILEW log{};
    log.LogFileName = argv[1];
    log.ProcessTraceMode = PROCESS_TRACE_MODE_EVENT_RECORD | PROCESS_TRACE_MODE_RAW_TIMESTAMP;
    log.EventRecordCallback = event;
    auto handle = OpenTraceW(&log);
    if (handle == INVALID_PROCESSTRACE_HANDLE) return 2;
    auto result = ProcessTrace(&handle, 1, nullptr, nullptr);
    CloseTrace(handle);
    return result == ERROR_SUCCESS && !log.EventsLost && !log.LogfileHeader.EventsLost ? 0 : 3;
}
