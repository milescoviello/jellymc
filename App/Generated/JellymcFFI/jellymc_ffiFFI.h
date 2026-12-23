
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef UNIFFI_SHARED_H
    #ifndef UNIFFI_SHARED_HEADER_V4
        #error Combining helper code from multiple versions of uniffi is not supported
    #endif // ndef UNIFFI_SHARED_HEADER_V4
#else
#define UNIFFI_SHARED_H
#define UNIFFI_SHARED_HEADER_V4

typedef struct RustBuffer
{
    uint64_t capacity;
    uint64_t len;
    uint8_t *_Nullable data;
} RustBuffer;

typedef struct ForeignBytes
{
    int32_t len;
    const uint8_t *_Nullable data;
} ForeignBytes;

typedef struct RustCallStatus {
    int8_t code;
    RustBuffer errorBuf;
} RustCallStatus;

#endif // def UNIFFI_SHARED_H
#ifndef UNIFFI_FFIDEF_RUST_FUTURE_CONTINUATION_CALLBACK
#define UNIFFI_FFIDEF_RUST_FUTURE_CONTINUATION_CALLBACK
typedef void (*UniffiRustFutureContinuationCallback)(uint64_t, int8_t
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_DROPPED_CALLBACK
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_DROPPED_CALLBACK
typedef void (*UniffiForeignFutureDroppedCallback)(uint64_t
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_FREE
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_FREE
typedef void (*UniffiCallbackInterfaceFree)(uint64_t
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_CLONE
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_CLONE
typedef uint64_t (*UniffiCallbackInterfaceClone)(uint64_t
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_DROPPED_CALLBACK_STRUCT
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_DROPPED_CALLBACK_STRUCT
typedef struct UniffiForeignFutureDroppedCallbackStruct {
    uint64_t handle;
    UniffiForeignFutureDroppedCallback _Nonnull free;
} UniffiForeignFutureDroppedCallbackStruct;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U8
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U8
typedef struct UniffiForeignFutureResultU8 {
    uint8_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultU8;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U8
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U8
typedef void (*UniffiForeignFutureCompleteU8)(uint64_t, UniffiForeignFutureResultU8
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I8
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I8
typedef struct UniffiForeignFutureResultI8 {
    int8_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultI8;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I8
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I8
typedef void (*UniffiForeignFutureCompleteI8)(uint64_t, UniffiForeignFutureResultI8
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U16
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U16
typedef struct UniffiForeignFutureResultU16 {
    uint16_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultU16;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U16
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U16
typedef void (*UniffiForeignFutureCompleteU16)(uint64_t, UniffiForeignFutureResultU16
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I16
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I16
typedef struct UniffiForeignFutureResultI16 {
    int16_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultI16;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I16
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I16
typedef void (*UniffiForeignFutureCompleteI16)(uint64_t, UniffiForeignFutureResultI16
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U32
typedef struct UniffiForeignFutureResultU32 {
    uint32_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultU32;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U32
typedef void (*UniffiForeignFutureCompleteU32)(uint64_t, UniffiForeignFutureResultU32
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I32
typedef struct UniffiForeignFutureResultI32 {
    int32_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultI32;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I32
typedef void (*UniffiForeignFutureCompleteI32)(uint64_t, UniffiForeignFutureResultI32
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_U64
typedef struct UniffiForeignFutureResultU64 {
    uint64_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultU64;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_U64
typedef void (*UniffiForeignFutureCompleteU64)(uint64_t, UniffiForeignFutureResultU64
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_I64
typedef struct UniffiForeignFutureResultI64 {
    int64_t returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultI64;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_I64
typedef void (*UniffiForeignFutureCompleteI64)(uint64_t, UniffiForeignFutureResultI64
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_F32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_F32
typedef struct UniffiForeignFutureResultF32 {
    float returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultF32;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_F32
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_F32
typedef void (*UniffiForeignFutureCompleteF32)(uint64_t, UniffiForeignFutureResultF32
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_F64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_F64
typedef struct UniffiForeignFutureResultF64 {
    double returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultF64;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_F64
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_F64
typedef void (*UniffiForeignFutureCompleteF64)(uint64_t, UniffiForeignFutureResultF64
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_RUST_BUFFER
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_RUST_BUFFER
typedef struct UniffiForeignFutureResultRustBuffer {
    RustBuffer returnValue;
    RustCallStatus callStatus;
} UniffiForeignFutureResultRustBuffer;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_RUST_BUFFER
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_RUST_BUFFER
typedef void (*UniffiForeignFutureCompleteRustBuffer)(uint64_t, UniffiForeignFutureResultRustBuffer
    );

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_VOID
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_RESULT_VOID
typedef struct UniffiForeignFutureResultVoid {
    RustCallStatus callStatus;
} UniffiForeignFutureResultVoid;

#endif
#ifndef UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_VOID
#define UNIFFI_FFIDEF_FOREIGN_FUTURE_COMPLETE_VOID
typedef void (*UniffiForeignFutureCompleteVoid)(uint64_t, UniffiForeignFutureResultVoid
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD0
typedef void (*UniffiCallbackInterfaceRemoteHooksMethod0)(uint64_t, RustBuffer, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD1
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD1
typedef void (*UniffiCallbackInterfaceRemoteHooksMethod1)(uint64_t, RustBuffer, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD2
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_REMOTE_HOOKS_METHOD2
typedef void (*UniffiCallbackInterfaceRemoteHooksMethod2)(uint64_t, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_CHANGE_LISTENER_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_CHANGE_LISTENER_METHOD0
typedef void (*UniffiCallbackInterfaceChangeListenerMethod0)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD0
typedef void (*UniffiCallbackInterfaceDownloaderBridgeMethod0)(uint64_t, uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD1
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD1
typedef void (*UniffiCallbackInterfaceDownloaderBridgeMethod1)(uint64_t, RustBuffer, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD2
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD2
typedef void (*UniffiCallbackInterfaceDownloaderBridgeMethod2)(uint64_t, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD3
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE_METHOD3
typedef void (*UniffiCallbackInterfaceDownloaderBridgeMethod3)(uint64_t, RustBuffer* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD0
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod0)(uint64_t, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD1
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD1
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod1)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD2
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD2
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod2)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD3
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD3
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod3)(uint64_t, double, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD4
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD4
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod4)(uint64_t, double, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD5
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD5
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod5)(uint64_t, int64_t, RustBuffer, int8_t* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD6
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD6
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod6)(uint64_t, RustBuffer, RustBuffer, int8_t* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD7
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_PLAYER_BRIDGE_METHOD7
typedef void (*UniffiCallbackInterfacePlayerBridgeMethod7)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD0
typedef void (*UniffiCallbackInterfaceSecretBridgeMethod0)(uint64_t, RustBuffer, RustBuffer* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD1
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD1
typedef void (*UniffiCallbackInterfaceSecretBridgeMethod1)(uint64_t, RustBuffer, RustBuffer, int8_t* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD2
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SECRET_BRIDGE_METHOD2
typedef void (*UniffiCallbackInterfaceSecretBridgeMethod2)(uint64_t, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SLEEP_HOOKS_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SLEEP_HOOKS_METHOD0
typedef void (*UniffiCallbackInterfaceSleepHooksMethod0)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SESSION_HOOKS_METHOD0
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SESSION_HOOKS_METHOD0
typedef void (*UniffiCallbackInterfaceSessionHooksMethod0)(uint64_t, RustBuffer, RustBuffer, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_CALLBACK_INTERFACE_SESSION_HOOKS_METHOD1
#define UNIFFI_FFIDEF_CALLBACK_INTERFACE_SESSION_HOOKS_METHOD1
typedef void (*UniffiCallbackInterfaceSessionHooksMethod1)(uint64_t, void* _Nonnull, 
        RustCallStatus *_Nonnull uniffiCallStatus
    );

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_REMOTE_HOOKS
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_REMOTE_HOOKS
typedef struct UniffiVTableCallbackInterfaceRemoteHooks {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceRemoteHooksMethod0 _Nonnull play;
    UniffiCallbackInterfaceRemoteHooksMethod1 _Nonnull message;
    UniffiCallbackInterfaceRemoteHooksMethod2 _Nonnull command;
} UniffiVTableCallbackInterfaceRemoteHooks;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_CHANGE_LISTENER
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_CHANGE_LISTENER
typedef struct UniffiVTableCallbackInterfaceChangeListener {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceChangeListenerMethod0 _Nonnull changed;
} UniffiVTableCallbackInterfaceChangeListener;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_DOWNLOADER_BRIDGE
typedef struct UniffiVTableCallbackInterfaceDownloaderBridge {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceDownloaderBridgeMethod0 _Nonnull attach;
    UniffiCallbackInterfaceDownloaderBridgeMethod1 _Nonnull start;
    UniffiCallbackInterfaceDownloaderBridgeMethod2 _Nonnull cancel;
    UniffiCallbackInterfaceDownloaderBridgeMethod3 _Nonnull runningIds;
} UniffiVTableCallbackInterfaceDownloaderBridge;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_PLAYER_BRIDGE
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_PLAYER_BRIDGE
typedef struct UniffiVTableCallbackInterfacePlayerBridge {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfacePlayerBridgeMethod0 _Nonnull load;
    UniffiCallbackInterfacePlayerBridgeMethod1 _Nonnull play;
    UniffiCallbackInterfacePlayerBridgeMethod2 _Nonnull pause;
    UniffiCallbackInterfacePlayerBridgeMethod3 _Nonnull seek;
    UniffiCallbackInterfacePlayerBridgeMethod4 _Nonnull setRate;
    UniffiCallbackInterfacePlayerBridgeMethod5 _Nonnull selectAudio;
    UniffiCallbackInterfacePlayerBridgeMethod6 _Nonnull selectSubtitle;
    UniffiCallbackInterfacePlayerBridgeMethod7 _Nonnull stop;
} UniffiVTableCallbackInterfacePlayerBridge;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SECRET_BRIDGE
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SECRET_BRIDGE
typedef struct UniffiVTableCallbackInterfaceSecretBridge {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceSecretBridgeMethod0 _Nonnull read;
    UniffiCallbackInterfaceSecretBridgeMethod1 _Nonnull write;
    UniffiCallbackInterfaceSecretBridgeMethod2 _Nonnull delete;
} UniffiVTableCallbackInterfaceSecretBridge;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SLEEP_HOOKS
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SLEEP_HOOKS
typedef struct UniffiVTableCallbackInterfaceSleepHooks {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceSleepHooksMethod0 _Nonnull fired;
} UniffiVTableCallbackInterfaceSleepHooks;

#endif
#ifndef UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SESSION_HOOKS
#define UNIFFI_FFIDEF_V_TABLE_CALLBACK_INTERFACE_SESSION_HOOKS
typedef struct UniffiVTableCallbackInterfaceSessionHooks {
    UniffiCallbackInterfaceFree _Nonnull uniffiFree;
    UniffiCallbackInterfaceClone _Nonnull uniffiClone;
    UniffiCallbackInterfaceSessionHooksMethod0 _Nonnull playNext;
    UniffiCallbackInterfaceSessionHooksMethod1 _Nonnull finished;
} UniffiVTableCallbackInterfaceSessionHooks;

#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_COREAPP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_COREAPP
uint64_t uniffi_jellymc_ffi_fn_clone_coreapp(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_COREAPP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_COREAPP
void uniffi_jellymc_ffi_fn_free_coreapp(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CONSTRUCTOR_COREAPP_NEW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CONSTRUCTOR_COREAPP_NEW
uint64_t uniffi_jellymc_ffi_fn_constructor_coreapp_new(RustBuffer setup, uint64_t secrets, uint64_t downloader, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ADD_ADDRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ADD_ADDRESS
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_add_address(uint64_t ptr, RustBuffer text
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ADD_TO_PLAYLIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ADD_TO_PLAYLIST
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_add_to_playlist(uint64_t ptr, RustBuffer item_json, RustBuffer playlist_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_CLIENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_CLIENT
RustBuffer uniffi_jellymc_ffi_fn_method_coreapp_client(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_COLLECTIONS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_COLLECTIONS
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_collections(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_DEVICE_ID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_DEVICE_ID
RustBuffer uniffi_jellymc_ffi_fn_method_coreapp_device_id(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_DOWNLOADS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_DOWNLOADS
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_downloads(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_GENRES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_GENRES
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_genres(uint64_t ptr, RustBuffer library_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_HOME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_HOME
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_home(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_IS_PLAYING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_IS_PLAYING
int8_t uniffi_jellymc_ffi_fn_method_coreapp_is_playing(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ITEM
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_ITEM
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_item(uint64_t ptr, RustBuffer id, RustBuffer placeholder_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LIBRARY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LIBRARY
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_library(uint64_t ptr, RustBuffer browse_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LIBRARY_FOR
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LIBRARY_FOR
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_library_for(uint64_t ptr, RustBuffer library_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOAD_PLAYLISTS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOAD_PLAYLISTS
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_load_playlists(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOCAL_PLAN_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOCAL_PLAN_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coreapp_local_plan_json(uint64_t ptr, RustBuffer item_id, double start, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOCK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_LOCK
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_lock(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_NEW_PLAYLIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_NEW_PLAYLIST
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_new_playlist(uint64_t ptr, RustBuffer name, RustBuffer item_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_PLAYBACK_ENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_PLAYBACK_ENDED
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_playback_ended(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_PLAYBACK_PREFERENCES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_PLAYBACK_PREFERENCES_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coreapp_playback_preferences_json(uint64_t ptr, RustBuffer network_kind, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RECOMMENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RECOMMENDED
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_recommended(uint64_t ptr, RustBuffer library_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RECONNECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RECONNECT
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_reconnect(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOTE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOTE
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_remote(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOVE_ADDRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOVE_ADDRESS
void uniffi_jellymc_ffi_fn_method_coreapp_remove_address(uint64_t ptr, RustBuffer address, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOVE_FROM_CONTINUE_WATCHING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_REMOVE_FROM_CONTINUE_WATCHING
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_remove_from_continue_watching(uint64_t ptr, RustBuffer item_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RESTORE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_RESTORE
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_restore(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SEARCH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SEARCH
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_search(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SEND_UNSENT_LOG
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SEND_UNSENT_LOG
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_send_unsent_log(uint64_t ptr, RustBuffer reason, RustBuffer header
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SESSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SESSION
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_session(uint64_t ptr, RustBuffer item_json, RustBuffer preferences_json, RustBuffer continuing_json, uint64_t player, uint64_t hooks, uint64_t sleep_timer, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_PLAYED
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_set_played(uint64_t ptr, RustBuffer item_json, int8_t played
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_PREFERENCES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_PREFERENCES_JSON
void uniffi_jellymc_ffi_fn_method_coreapp_set_preferences_json(uint64_t ptr, RustBuffer json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_REMOTE_HOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SET_REMOTE_HOOKS
void uniffi_jellymc_ffi_fn_method_coreapp_set_remote_hooks(uint64_t ptr, uint64_t hooks, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SIGN_IN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SIGN_IN
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_sign_in(uint64_t ptr, RustBuffer address, RustBuffer username, RustBuffer password
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SIGN_OUT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SIGN_OUT
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_sign_out(uint64_t ptr, int8_t tell_server
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SLEEP_TIMER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SLEEP_TIMER
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_sleep_timer(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coreapp_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_UNLOCK_WITH_PASSWORD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_COREAPP_UNLOCK_WITH_PASSWORD
uint64_t uniffi_jellymc_ffi_fn_method_coreapp_unlock_with_password(uint64_t ptr, RustBuffer password
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CORECLIENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CORECLIENT
uint64_t uniffi_jellymc_ffi_fn_clone_coreclient(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CORECLIENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CORECLIENT
void uniffi_jellymc_ffi_fn_free_coreclient(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_BASE_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_BASE_URL
RustBuffer uniffi_jellymc_ffi_fn_method_coreclient_base_url(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_PLAY
uint64_t uniffi_jellymc_ffi_fn_method_coreclient_play(uint64_t ptr, RustBuffer item_id, RustBuffer session_id, RustBuffer start, RustBuffer media_source_id, RustBuffer audio_index, RustBuffer subtitle_index
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_REMOTE_SESSIONS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_REMOTE_SESSIONS_JSON
uint64_t uniffi_jellymc_ffi_fn_method_coreclient_remote_sessions_json(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_SEND_LOG
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_SEND_LOG
uint64_t uniffi_jellymc_ffi_fn_method_coreclient_send_log(uint64_t ptr, RustBuffer text
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_TOKEN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_TOKEN
RustBuffer uniffi_jellymc_ffi_fn_method_coreclient_token(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_USER_ID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORECLIENT_USER_ID
RustBuffer uniffi_jellymc_ffi_fn_method_coreclient_user_id(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_REMOTEHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_REMOTEHOOKS
uint64_t uniffi_jellymc_ffi_fn_clone_remotehooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_REMOTEHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_REMOTEHOOKS
void uniffi_jellymc_ffi_fn_free_remotehooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_REMOTEHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_REMOTEHOOKS
void uniffi_jellymc_ffi_fn_init_callback_vtable_remotehooks(const UniffiVTableCallbackInterfaceRemoteHooks* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_PLAY
void uniffi_jellymc_ffi_fn_method_remotehooks_play(uint64_t ptr, RustBuffer item_json, RustBuffer request_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_MESSAGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_MESSAGE
void uniffi_jellymc_ffi_fn_method_remotehooks_message(uint64_t ptr, RustBuffer header, RustBuffer text, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_COMMAND
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEHOOKS_COMMAND
void uniffi_jellymc_ffi_fn_method_remotehooks_command(uint64_t ptr, RustBuffer command_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CHANGELISTENER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CHANGELISTENER
uint64_t uniffi_jellymc_ffi_fn_clone_changelistener(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CHANGELISTENER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CHANGELISTENER
void uniffi_jellymc_ffi_fn_free_changelistener(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_CHANGELISTENER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_CHANGELISTENER
void uniffi_jellymc_ffi_fn_init_callback_vtable_changelistener(const UniffiVTableCallbackInterfaceChangeListener* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CHANGELISTENER_CHANGED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CHANGELISTENER_CHANGED
void uniffi_jellymc_ffi_fn_method_changelistener_changed(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADSINK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADSINK
uint64_t uniffi_jellymc_ffi_fn_clone_downloadsink(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADSINK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADSINK
void uniffi_jellymc_ffi_fn_free_downloadsink(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSINK_FINISHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSINK_FINISHED
void uniffi_jellymc_ffi_fn_method_downloadsink_finished(uint64_t ptr, RustBuffer id, RustBuffer staged_path, RustBuffer error, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSINK_PROGRESSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSINK_PROGRESSED
void uniffi_jellymc_ffi_fn_method_downloadsink_progressed(uint64_t ptr, RustBuffer id, double fraction, RustBuffer bytes, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADERBRIDGE
uint64_t uniffi_jellymc_ffi_fn_clone_downloaderbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADERBRIDGE
void uniffi_jellymc_ffi_fn_free_downloaderbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_DOWNLOADERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_DOWNLOADERBRIDGE
void uniffi_jellymc_ffi_fn_init_callback_vtable_downloaderbridge(const UniffiVTableCallbackInterfaceDownloaderBridge* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_ATTACH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_ATTACH
void uniffi_jellymc_ffi_fn_method_downloaderbridge_attach(uint64_t ptr, uint64_t sink, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_START
void uniffi_jellymc_ffi_fn_method_downloaderbridge_start(uint64_t ptr, RustBuffer id, RustBuffer url, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_CANCEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_CANCEL
void uniffi_jellymc_ffi_fn_method_downloaderbridge_cancel(uint64_t ptr, RustBuffer id, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_RUNNING_IDS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADERBRIDGE_RUNNING_IDS
RustBuffer uniffi_jellymc_ffi_fn_method_downloaderbridge_running_ids(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_PLAYERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_PLAYERBRIDGE
uint64_t uniffi_jellymc_ffi_fn_clone_playerbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_PLAYERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_PLAYERBRIDGE
void uniffi_jellymc_ffi_fn_free_playerbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_PLAYERBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_PLAYERBRIDGE
void uniffi_jellymc_ffi_fn_init_callback_vtable_playerbridge(const UniffiVTableCallbackInterfacePlayerBridge* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_LOAD
void uniffi_jellymc_ffi_fn_method_playerbridge_load(uint64_t ptr, RustBuffer plan_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_PLAY
void uniffi_jellymc_ffi_fn_method_playerbridge_play(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_PAUSE
void uniffi_jellymc_ffi_fn_method_playerbridge_pause(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SEEK
void uniffi_jellymc_ffi_fn_method_playerbridge_seek(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SET_RATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SET_RATE
void uniffi_jellymc_ffi_fn_method_playerbridge_set_rate(uint64_t ptr, double rate, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SELECT_AUDIO
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SELECT_AUDIO
int8_t uniffi_jellymc_ffi_fn_method_playerbridge_select_audio(uint64_t ptr, int64_t stream_index, RustBuffer plan_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SELECT_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_SELECT_SUBTITLE
int8_t uniffi_jellymc_ffi_fn_method_playerbridge_select_subtitle(uint64_t ptr, RustBuffer stream_index, RustBuffer plan_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_PLAYERBRIDGE_STOP
void uniffi_jellymc_ffi_fn_method_playerbridge_stop(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SECRETBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SECRETBRIDGE
uint64_t uniffi_jellymc_ffi_fn_clone_secretbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SECRETBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SECRETBRIDGE
void uniffi_jellymc_ffi_fn_free_secretbridge(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SECRETBRIDGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SECRETBRIDGE
void uniffi_jellymc_ffi_fn_init_callback_vtable_secretbridge(const UniffiVTableCallbackInterfaceSecretBridge* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_READ
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_READ
RustBuffer uniffi_jellymc_ffi_fn_method_secretbridge_read(uint64_t ptr, RustBuffer account, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_WRITE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_WRITE
int8_t uniffi_jellymc_ffi_fn_method_secretbridge_write(uint64_t ptr, RustBuffer account, RustBuffer data, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_DELETE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SECRETBRIDGE_DELETE
void uniffi_jellymc_ffi_fn_method_secretbridge_delete(uint64_t ptr, RustBuffer account, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SUBSCRIPTION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SUBSCRIPTION
uint64_t uniffi_jellymc_ffi_fn_clone_subscription(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SUBSCRIPTION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SUBSCRIPTION
void uniffi_jellymc_ffi_fn_free_subscription(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SUBSCRIPTION_CANCEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SUBSCRIPTION_CANCEL
void uniffi_jellymc_ffi_fn_method_subscription_cancel(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CAPTIONSOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CAPTIONSOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_captionsobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CAPTIONSOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CAPTIONSOBJECT
void uniffi_jellymc_ffi_fn_free_captionsobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CONSTRUCTOR_CAPTIONSOBJECT_PARSING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CONSTRUCTOR_CAPTIONSOBJECT_PARSING
uint64_t uniffi_jellymc_ffi_fn_constructor_captionsobject_parsing(RustBuffer source, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_CUE_COUNT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_CUE_COUNT
int64_t uniffi_jellymc_ffi_fn_method_captionsobject_cue_count(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_FIRST_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_FIRST_START
RustBuffer uniffi_jellymc_ffi_fn_method_captionsobject_first_start(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_TEXT_AT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CAPTIONSOBJECT_TEXT_AT
RustBuffer uniffi_jellymc_ffi_fn_method_captionsobject_text_at(uint64_t ptr, double time, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADSOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_DOWNLOADSOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_downloadsobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADSOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_DOWNLOADSOBJECT
void uniffi_jellymc_ffi_fn_free_downloadsobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD
void uniffi_jellymc_ffi_fn_method_downloadsobject_download(uint64_t ptr, RustBuffer item_json, RustBuffer quality_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD_ALL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD_ALL
uint64_t uniffi_jellymc_ffi_fn_method_downloadsobject_download_all(uint64_t ptr, RustBuffer episodes_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD_FOR_PLAYER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_DOWNLOAD_FOR_PLAYER
uint64_t uniffi_jellymc_ffi_fn_method_downloadsobject_download_for_player(uint64_t ptr, RustBuffer item_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_RECORDS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_RECORDS_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_downloadsobject_records_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_REMOVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_REMOVE
void uniffi_jellymc_ffi_fn_method_downloadsobject_remove(uint64_t ptr, RustBuffer item_id, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_RETRY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_RETRY
void uniffi_jellymc_ffi_fn_method_downloadsobject_retry(uint64_t ptr, RustBuffer item_id, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_ROOT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_ROOT
RustBuffer uniffi_jellymc_ffi_fn_method_downloadsobject_root(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_downloadsobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_TOTAL_BYTES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_DOWNLOADSOBJECT_TOTAL_BYTES
int64_t uniffi_jellymc_ffi_fn_method_downloadsobject_total_bytes(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_GENRESOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_GENRESOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_genresobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_GENRESOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_GENRESOBJECT
void uniffi_jellymc_ffi_fn_free_genresobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_BROWSE_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_BROWSE_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_genresobject_browse_json(uint64_t ptr, RustBuffer genre_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_GENRES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_GENRES_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_genresobject_genres_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_LOAD
uint64_t uniffi_jellymc_ffi_fn_method_genresobject_load(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_GENRESOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_genresobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_HOMEOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_HOMEOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_homeobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_HOMEOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_HOMEOBJECT
void uniffi_jellymc_ffi_fn_free_homeobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_LOAD
uint64_t uniffi_jellymc_ffi_fn_method_homeobject_load(uint64_t ptr, int8_t force
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_LOAD_HOME_SETTINGS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_LOAD_HOME_SETTINGS
uint64_t uniffi_jellymc_ffi_fn_method_homeobject_load_home_settings(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_OFFLINE_ROWS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_OFFLINE_ROWS_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_homeobject_offline_rows_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_REPLACE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_REPLACE
void uniffi_jellymc_ffi_fn_method_homeobject_replace(uint64_t ptr, RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_RESET
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_RESET
void uniffi_jellymc_ffi_fn_method_homeobject_reset(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SET_ON_HOME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SET_ON_HOME
uint64_t uniffi_jellymc_ffi_fn_method_homeobject_set_on_home(uint64_t ptr, RustBuffer library_json, int8_t shown
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_homeobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_HOMEOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_homeobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_ITEMOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_ITEMOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_itemobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_ITEMOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_ITEMOBJECT
void uniffi_jellymc_ffi_fn_free_itemobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_LOAD
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_load(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SET_EPISODE_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SET_EPISODE_PLAYED
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_set_episode_played(uint64_t ptr, RustBuffer episode_json, int8_t played
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SHUFFLED_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SHUFFLED_JSON
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_shuffled_json(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_itemobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_TOGGLE_FAVORITE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_TOGGLE_FAVORITE
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_toggle_favorite(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_TOGGLE_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_ITEMOBJECT_TOGGLE_PLAYED
uint64_t uniffi_jellymc_ffi_fn_method_itemobject_toggle_played(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_LIBRARYOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_LIBRARYOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_libraryobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_LIBRARYOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_LIBRARYOBJECT
void uniffi_jellymc_ffi_fn_free_libraryobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_ACTIVE_FILTERS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_ACTIVE_FILTERS
int64_t uniffi_jellymc_ffi_fn_method_libraryobject_active_filters(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_BROWSE_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_BROWSE_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_libraryobject_browse_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_CLEAR_FILTERS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_CLEAR_FILTERS
void uniffi_jellymc_ffi_fn_method_libraryobject_clear_filters(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_INDEX_OF
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_INDEX_OF
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_index_of(uint64_t ptr, RustBuffer letter
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_load(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD_MORE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD_MORE
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_load_more(uint64_t ptr
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD_THROUGH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_LOAD_THROUGH
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_load_through(uint64_t ptr, int64_t index
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_DESCENDING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_DESCENDING
void uniffi_jellymc_ffi_fn_method_libraryobject_set_descending(uint64_t ptr, int8_t descending, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_NARROWING_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_NARROWING_JSON
void uniffi_jellymc_ffi_fn_method_libraryobject_set_narrowing_json(uint64_t ptr, RustBuffer json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_SORT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SET_SORT
void uniffi_jellymc_ffi_fn_method_libraryobject_set_sort(uint64_t ptr, RustBuffer sort, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SHUFFLED_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SHUFFLED_JSON
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_shuffled_json(uint64_t ptr, int64_t limit
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_libraryobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_STYLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_STYLE
RustBuffer uniffi_jellymc_ffi_fn_method_libraryobject_style(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_libraryobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_TITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LIBRARYOBJECT_TITLE
RustBuffer uniffi_jellymc_ffi_fn_method_libraryobject_title(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_LOCKOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_LOCKOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_lockobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_LOCKOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_LOCKOBJECT
void uniffi_jellymc_ffi_fn_free_lockobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_ATTEMPT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_ATTEMPT
RustBuffer uniffi_jellymc_ffi_fn_method_lockobject_attempt(uint64_t ptr, RustBuffer pin, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_BECAME_ACTIVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_BECAME_ACTIVE
void uniffi_jellymc_ffi_fn_method_lockobject_became_active(uint64_t ptr, int8_t playing, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_BECAME_INACTIVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_BECAME_INACTIVE
void uniffi_jellymc_ffi_fn_method_lockobject_became_inactive(uint64_t ptr, int8_t playing, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_CHECK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_CHECK
RustBuffer uniffi_jellymc_ffi_fn_method_lockobject_check(uint64_t ptr, RustBuffer pin, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_ENTERED_BACKGROUND
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_ENTERED_BACKGROUND
void uniffi_jellymc_ffi_fn_method_lockobject_entered_background(uint64_t ptr, int8_t playing, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_LOCK_NOW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_LOCK_NOW
void uniffi_jellymc_ffi_fn_method_lockobject_lock_now(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SET_DELAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SET_DELAY
void uniffi_jellymc_ffi_fn_method_lockobject_set_delay(uint64_t ptr, int64_t seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SET_PIN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SET_PIN
void uniffi_jellymc_ffi_fn_method_lockobject_set_pin(uint64_t ptr, RustBuffer pin, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_lockobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_lockobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_TURN_OFF
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_TURN_OFF
void uniffi_jellymc_ffi_fn_method_lockobject_turn_off(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_WAIT_UNTIL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_WAIT_UNTIL
RustBuffer uniffi_jellymc_ffi_fn_method_lockobject_wait_until(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_WENT_AWAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_LOCKOBJECT_WENT_AWAY
void uniffi_jellymc_ffi_fn_method_lockobject_went_away(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_RECOMMENDEDOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_RECOMMENDEDOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_recommendedobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_RECOMMENDEDOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_RECOMMENDEDOBJECT
void uniffi_jellymc_ffi_fn_free_recommendedobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_LOAD
uint64_t uniffi_jellymc_ffi_fn_method_recommendedobject_load(uint64_t ptr, int8_t force
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_recommendedobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_RECOMMENDEDOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_recommendedobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_REMOTEOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_REMOTEOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_remoteobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_REMOTEOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_REMOTEOBJECT
void uniffi_jellymc_ffi_fn_free_remoteobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_FOLLOW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_FOLLOW
void uniffi_jellymc_ffi_fn_method_remoteobject_follow(uint64_t ptr, RustBuffer session_json, RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_IS_PAUSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_IS_PAUSED
int8_t uniffi_jellymc_ffi_fn_method_remoteobject_is_paused(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_NEXT
void uniffi_jellymc_ffi_fn_method_remoteobject_next(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_POSITION_AT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_POSITION_AT
double uniffi_jellymc_ffi_fn_method_remoteobject_position_at(uint64_t ptr, double seconds_since_1970, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SEEK
void uniffi_jellymc_ffi_fn_method_remoteobject_seek(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SET_ON_SCREEN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SET_ON_SCREEN
void uniffi_jellymc_ffi_fn_method_remoteobject_set_on_screen(uint64_t ptr, int8_t on_screen, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SKIP
void uniffi_jellymc_ffi_fn_method_remoteobject_skip(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_remoteobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_START
void uniffi_jellymc_ffi_fn_method_remoteobject_start(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_STOP
void uniffi_jellymc_ffi_fn_method_remoteobject_stop(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_STOP_PLAYBACK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_STOP_PLAYBACK
void uniffi_jellymc_ffi_fn_method_remoteobject_stop_playback(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_remoteobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_TOGGLE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_REMOTEOBJECT_TOGGLE_PAUSE
void uniffi_jellymc_ffi_fn_method_remoteobject_toggle_pause(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SEARCHOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SEARCHOBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_searchobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SEARCHOBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SEARCHOBJECT
void uniffi_jellymc_ffi_fn_free_searchobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_CLEAR_RECENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_CLEAR_RECENT
void uniffi_jellymc_ffi_fn_method_searchobject_clear_recent(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_REMEMBER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_REMEMBER
void uniffi_jellymc_ffi_fn_method_searchobject_remember(uint64_t ptr, RustBuffer searched, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SET_QUERY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SET_QUERY
void uniffi_jellymc_ffi_fn_method_searchobject_set_query(uint64_t ptr, RustBuffer query, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SNAPSHOT_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_searchobject_snapshot_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SEARCHOBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_searchobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SLEEPHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SLEEPHOOKS
uint64_t uniffi_jellymc_ffi_fn_clone_sleephooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SLEEPHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SLEEPHOOKS
void uniffi_jellymc_ffi_fn_free_sleephooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SLEEPHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SLEEPHOOKS
void uniffi_jellymc_ffi_fn_init_callback_vtable_sleephooks(const UniffiVTableCallbackInterfaceSleepHooks* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPHOOKS_FIRED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPHOOKS_FIRED
void uniffi_jellymc_ffi_fn_method_sleephooks_fired(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SLEEPTIMEROBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SLEEPTIMEROBJECT
uint64_t uniffi_jellymc_ffi_fn_clone_sleeptimerobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SLEEPTIMEROBJECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SLEEPTIMEROBJECT
void uniffi_jellymc_ffi_fn_free_sleeptimerobject(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_CHOICE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_CHOICE
RustBuffer uniffi_jellymc_ffi_fn_method_sleeptimerobject_choice(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_DEADLINE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_DEADLINE
RustBuffer uniffi_jellymc_ffi_fn_method_sleeptimerobject_deadline(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_ITEM_ENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_ITEM_ENDED
int8_t uniffi_jellymc_ffi_fn_method_sleeptimerobject_item_ended(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_ON_FIRE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_ON_FIRE
void uniffi_jellymc_ffi_fn_method_sleeptimerobject_on_fire(uint64_t ptr, uint64_t hooks, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_SET
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_SET
void uniffi_jellymc_ffi_fn_method_sleeptimerobject_set(uint64_t ptr, RustBuffer choice, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SLEEPTIMEROBJECT_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_sleeptimerobject_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CORESESSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_CORESESSION
uint64_t uniffi_jellymc_ffi_fn_clone_coresession(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CORESESSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_CORESESSION
void uniffi_jellymc_ffi_fn_free_coresession(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_CANCEL_COUNTDOWN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_CANCEL_COUNTDOWN
void uniffi_jellymc_ffi_fn_method_coresession_cancel_countdown(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_DETAILS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_DETAILS_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_details_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_DISMISS_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_DISMISS_SKIP
void uniffi_jellymc_ffi_fn_method_coresession_dismiss_skip(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_END
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_END
void uniffi_jellymc_ffi_fn_method_coresession_end(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_HANDLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_HANDLE
void uniffi_jellymc_ffi_fn_method_coresession_handle(uint64_t ptr, RustBuffer event, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_ITEM_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_ITEM_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_item_json(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_LOG_NAME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_LOG_NAME
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_log_name(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PLAY_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PLAY_NEXT
void uniffi_jellymc_ffi_fn_method_coresession_play_next(uint64_t ptr, RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PREVIEW_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PREVIEW_JSON
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_preview_json(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PROGRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_PROGRESS
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_progress(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_RELOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_RELOAD
void uniffi_jellymc_ffi_fn_method_coresession_reload(uint64_t ptr, RustBuffer audio_index, RustBuffer subtitle_index, int8_t force_transcode, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_RETRY_WITH_TRANSCODE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_RETRY_WITH_TRANSCODE
void uniffi_jellymc_ffi_fn_method_coresession_retry_with_transcode(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SEEK
void uniffi_jellymc_ffi_fn_method_coresession_seek(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SELECT_AUDIO
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SELECT_AUDIO
void uniffi_jellymc_ffi_fn_method_coresession_select_audio(uint64_t ptr, int64_t stream_index, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SELECT_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SELECT_SUBTITLE
void uniffi_jellymc_ffi_fn_method_coresession_select_subtitle(uint64_t ptr, RustBuffer stream_index, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_MAX_BITRATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_MAX_BITRATE
void uniffi_jellymc_ffi_fn_method_coresession_set_max_bitrate(uint64_t ptr, int64_t bits, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_PAUSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_PAUSED
void uniffi_jellymc_ffi_fn_method_coresession_set_paused(uint64_t ptr, int8_t paused, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_RATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SET_RATE
void uniffi_jellymc_ffi_fn_method_coresession_set_rate(uint64_t ptr, double rate, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP
void uniffi_jellymc_ffi_fn_method_coresession_skip(uint64_t ptr, double seconds, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP_CHAPTER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP_CHAPTER
void uniffi_jellymc_ffi_fn_method_coresession_skip_chapter(uint64_t ptr, int8_t forward, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP_SEGMENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SKIP_SEGMENT
void uniffi_jellymc_ffi_fn_method_coresession_skip_segment(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_START
uint64_t uniffi_jellymc_ffi_fn_method_coresession_start(uint64_t ptr, RustBuffer options_json
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_STOP
void uniffi_jellymc_ffi_fn_method_coresession_stop(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SUBSCRIBE
uint64_t uniffi_jellymc_ffi_fn_method_coresession_subscribe(uint64_t ptr, uint64_t listener, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_SUBTITLE
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_subtitle(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_TITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_TITLE
RustBuffer uniffi_jellymc_ffi_fn_method_coresession_title(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_TOGGLE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_CORESESSION_TOGGLE_PAUSE
void uniffi_jellymc_ffi_fn_method_coresession_toggle_pause(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SESSIONHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_CLONE_SESSIONHOOKS
uint64_t uniffi_jellymc_ffi_fn_clone_sessionhooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SESSIONHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FREE_SESSIONHOOKS
void uniffi_jellymc_ffi_fn_free_sessionhooks(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SESSIONHOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_INIT_CALLBACK_VTABLE_SESSIONHOOKS
void uniffi_jellymc_ffi_fn_init_callback_vtable_sessionhooks(const UniffiVTableCallbackInterfaceSessionHooks* _Nonnull vtable
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SESSIONHOOKS_PLAY_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SESSIONHOOKS_PLAY_NEXT
void uniffi_jellymc_ffi_fn_method_sessionhooks_play_next(uint64_t ptr, RustBuffer item_json, RustBuffer continuing_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SESSIONHOOKS_FINISHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_METHOD_SESSIONHOOKS_FINISHED
void uniffi_jellymc_ffi_fn_method_sessionhooks_finished(uint64_t ptr, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_CORE_VERSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_CORE_VERSION
RustBuffer uniffi_jellymc_ffi_fn_func_core_version(RustCallStatus *_Nonnull out_status
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_ARTWORK_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_ARTWORK_URL
RustBuffer uniffi_jellymc_ffi_fn_func_artwork_url(RustBuffer kind, RustBuffer item_json, uint64_t client, int64_t width, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_BLUR_HASH_LIGHTNESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_BLUR_HASH_LIGHTNESS
RustBuffer uniffi_jellymc_ffi_fn_func_blur_hash_lightness(RustBuffer hash, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DEFAULT_SEGMENT_ACTION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DEFAULT_SEGMENT_ACTION
RustBuffer uniffi_jellymc_ffi_fn_func_default_segment_action(RustBuffer kind, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_PERSIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_PERSIST
void uniffi_jellymc_ffi_fn_func_diagnostics_persist(RustBuffer directory, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_RECORD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_RECORD
void uniffi_jellymc_ffi_fn_func_diagnostics_record(RustBuffer category, RustBuffer message, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_TEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_DIAGNOSTICS_TEXT
RustBuffer uniffi_jellymc_ffi_fn_func_diagnostics_text(RustCallStatus *_Nonnull out_status
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_HOME_SHOWS_LATEST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_HOME_SHOWS_LATEST
int8_t uniffi_jellymc_ffi_fn_func_home_shows_latest(RustBuffer view_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_INITIAL_TRACKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_INITIAL_TRACKS
RustBuffer uniffi_jellymc_ffi_fn_func_initial_tracks(RustBuffer preferences_json, RustBuffer source_json, RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PIN_IS_VALID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PIN_IS_VALID
int8_t uniffi_jellymc_ffi_fn_func_pin_is_valid(RustBuffer pin, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CARD_LINES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CARD_LINES
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_card_lines(RustBuffer item_json, RustBuffer style_name, int8_t on_parent, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CAST_AND_CREW_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CAST_AND_CREW_JSON
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_cast_and_crew_json(RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CLOCK_TIME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CLOCK_TIME
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_clock_time(double seconds_since_1970, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CREDITS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_CREDITS
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_credits(RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_MEDIA_ROWS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_MEDIA_ROWS
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_media_rows(RustBuffer source_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_META_LINE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_META_LINE
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_meta_line(RustBuffer item_json, double now, int8_t episode_label, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PERSON_CARD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PERSON_CARD
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_person_card(RustBuffer person_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PLAIN_TEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PLAIN_TEXT
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_plain_text(RustBuffer html, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PLAY_LABEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_PLAY_LABEL
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_play_label(RustBuffer playable_json, RustBuffer page_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_RATINGS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_RATINGS
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_ratings(RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_UNWATCHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_PRESENTATION_UNWATCHED
RustBuffer uniffi_jellymc_ffi_fn_func_presentation_unwatched(RustBuffer item_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_WEB_VTT_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_FN_FUNC_WEB_VTT_URL
RustBuffer uniffi_jellymc_ffi_fn_func_web_vtt_url(RustBuffer subtitle_json, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_ALLOC
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_ALLOC
RustBuffer ffi_jellymc_ffi_rustbuffer_alloc(uint64_t size, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_FROM_BYTES
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_FROM_BYTES
RustBuffer ffi_jellymc_ffi_rustbuffer_from_bytes(ForeignBytes bytes, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_FREE
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_FREE
void ffi_jellymc_ffi_rustbuffer_free(RustBuffer buf, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_RESERVE
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUSTBUFFER_RESERVE
RustBuffer ffi_jellymc_ffi_rustbuffer_reserve(RustBuffer buf, uint64_t additional, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U8
void ffi_jellymc_ffi_rust_future_poll_u8(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U8
void ffi_jellymc_ffi_rust_future_cancel_u8(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U8
void ffi_jellymc_ffi_rust_future_free_u8(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U8
uint8_t ffi_jellymc_ffi_rust_future_complete_u8(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I8
void ffi_jellymc_ffi_rust_future_poll_i8(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I8
void ffi_jellymc_ffi_rust_future_cancel_i8(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I8
void ffi_jellymc_ffi_rust_future_free_i8(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I8
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I8
int8_t ffi_jellymc_ffi_rust_future_complete_i8(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U16
void ffi_jellymc_ffi_rust_future_poll_u16(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U16
void ffi_jellymc_ffi_rust_future_cancel_u16(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U16
void ffi_jellymc_ffi_rust_future_free_u16(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U16
uint16_t ffi_jellymc_ffi_rust_future_complete_u16(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I16
void ffi_jellymc_ffi_rust_future_poll_i16(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I16
void ffi_jellymc_ffi_rust_future_cancel_i16(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I16
void ffi_jellymc_ffi_rust_future_free_i16(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I16
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I16
int16_t ffi_jellymc_ffi_rust_future_complete_i16(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U32
void ffi_jellymc_ffi_rust_future_poll_u32(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U32
void ffi_jellymc_ffi_rust_future_cancel_u32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U32
void ffi_jellymc_ffi_rust_future_free_u32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U32
uint32_t ffi_jellymc_ffi_rust_future_complete_u32(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I32
void ffi_jellymc_ffi_rust_future_poll_i32(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I32
void ffi_jellymc_ffi_rust_future_cancel_i32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I32
void ffi_jellymc_ffi_rust_future_free_i32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I32
int32_t ffi_jellymc_ffi_rust_future_complete_i32(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_U64
void ffi_jellymc_ffi_rust_future_poll_u64(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_U64
void ffi_jellymc_ffi_rust_future_cancel_u64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_U64
void ffi_jellymc_ffi_rust_future_free_u64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_U64
uint64_t ffi_jellymc_ffi_rust_future_complete_u64(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_I64
void ffi_jellymc_ffi_rust_future_poll_i64(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_I64
void ffi_jellymc_ffi_rust_future_cancel_i64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_I64
void ffi_jellymc_ffi_rust_future_free_i64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_I64
int64_t ffi_jellymc_ffi_rust_future_complete_i64(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_F32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_F32
void ffi_jellymc_ffi_rust_future_poll_f32(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_F32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_F32
void ffi_jellymc_ffi_rust_future_cancel_f32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_F32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_F32
void ffi_jellymc_ffi_rust_future_free_f32(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_F32
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_F32
float ffi_jellymc_ffi_rust_future_complete_f32(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_F64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_F64
void ffi_jellymc_ffi_rust_future_poll_f64(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_F64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_F64
void ffi_jellymc_ffi_rust_future_cancel_f64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_F64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_F64
void ffi_jellymc_ffi_rust_future_free_f64(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_F64
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_F64
double ffi_jellymc_ffi_rust_future_complete_f64(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_RUST_BUFFER
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_RUST_BUFFER
void ffi_jellymc_ffi_rust_future_poll_rust_buffer(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_RUST_BUFFER
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_RUST_BUFFER
void ffi_jellymc_ffi_rust_future_cancel_rust_buffer(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_RUST_BUFFER
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_RUST_BUFFER
void ffi_jellymc_ffi_rust_future_free_rust_buffer(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_RUST_BUFFER
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_RUST_BUFFER
RustBuffer ffi_jellymc_ffi_rust_future_complete_rust_buffer(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_VOID
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_POLL_VOID
void ffi_jellymc_ffi_rust_future_poll_void(uint64_t handle, UniffiRustFutureContinuationCallback _Nonnull callback, uint64_t callback_data
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_VOID
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_CANCEL_VOID
void ffi_jellymc_ffi_rust_future_cancel_void(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_VOID
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_FREE_VOID
void ffi_jellymc_ffi_rust_future_free_void(uint64_t handle
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_VOID
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_RUST_FUTURE_COMPLETE_VOID
void ffi_jellymc_ffi_rust_future_complete_void(uint64_t handle, RustCallStatus *_Nonnull out_status
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_CORE_VERSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_CORE_VERSION
uint16_t uniffi_jellymc_ffi_checksum_func_core_version(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_ARTWORK_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_ARTWORK_URL
uint16_t uniffi_jellymc_ffi_checksum_func_artwork_url(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_BLUR_HASH_LIGHTNESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_BLUR_HASH_LIGHTNESS
uint16_t uniffi_jellymc_ffi_checksum_func_blur_hash_lightness(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DEFAULT_SEGMENT_ACTION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DEFAULT_SEGMENT_ACTION
uint16_t uniffi_jellymc_ffi_checksum_func_default_segment_action(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_PERSIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_PERSIST
uint16_t uniffi_jellymc_ffi_checksum_func_diagnostics_persist(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_RECORD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_RECORD
uint16_t uniffi_jellymc_ffi_checksum_func_diagnostics_record(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_TEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_DIAGNOSTICS_TEXT
uint16_t uniffi_jellymc_ffi_checksum_func_diagnostics_text(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_HOME_SHOWS_LATEST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_HOME_SHOWS_LATEST
uint16_t uniffi_jellymc_ffi_checksum_func_home_shows_latest(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_INITIAL_TRACKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_INITIAL_TRACKS
uint16_t uniffi_jellymc_ffi_checksum_func_initial_tracks(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PIN_IS_VALID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PIN_IS_VALID
uint16_t uniffi_jellymc_ffi_checksum_func_pin_is_valid(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CARD_LINES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CARD_LINES
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_card_lines(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CAST_AND_CREW_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CAST_AND_CREW_JSON
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_cast_and_crew_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CLOCK_TIME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CLOCK_TIME
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_clock_time(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CREDITS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_CREDITS
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_credits(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_MEDIA_ROWS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_MEDIA_ROWS
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_media_rows(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_META_LINE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_META_LINE
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_meta_line(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PERSON_CARD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PERSON_CARD
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_person_card(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PLAIN_TEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PLAIN_TEXT
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_plain_text(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PLAY_LABEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_PLAY_LABEL
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_play_label(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_RATINGS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_RATINGS
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_ratings(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_UNWATCHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_PRESENTATION_UNWATCHED
uint16_t uniffi_jellymc_ffi_checksum_func_presentation_unwatched(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_WEB_VTT_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_FUNC_WEB_VTT_URL
uint16_t uniffi_jellymc_ffi_checksum_func_web_vtt_url(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ADD_ADDRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ADD_ADDRESS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_add_address(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ADD_TO_PLAYLIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ADD_TO_PLAYLIST
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_add_to_playlist(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_CLIENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_CLIENT
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_client(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_COLLECTIONS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_COLLECTIONS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_collections(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_DEVICE_ID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_DEVICE_ID
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_device_id(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_DOWNLOADS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_DOWNLOADS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_downloads(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_GENRES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_GENRES
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_genres(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_HOME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_HOME
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_home(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_IS_PLAYING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_IS_PLAYING
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_is_playing(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ITEM
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_ITEM
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_item(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LIBRARY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LIBRARY
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_library(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LIBRARY_FOR
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LIBRARY_FOR
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_library_for(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOAD_PLAYLISTS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOAD_PLAYLISTS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_load_playlists(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOCAL_PLAN_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOCAL_PLAN_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_local_plan_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOCK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_LOCK
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_lock(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_NEW_PLAYLIST
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_NEW_PLAYLIST
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_new_playlist(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_PLAYBACK_ENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_PLAYBACK_ENDED
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_playback_ended(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_PLAYBACK_PREFERENCES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_PLAYBACK_PREFERENCES_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_playback_preferences_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RECOMMENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RECOMMENDED
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_recommended(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RECONNECT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RECONNECT
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_reconnect(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOTE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOTE
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_remote(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOVE_ADDRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOVE_ADDRESS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_remove_address(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOVE_FROM_CONTINUE_WATCHING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_REMOVE_FROM_CONTINUE_WATCHING
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_remove_from_continue_watching(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RESTORE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_RESTORE
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_restore(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SEARCH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SEARCH
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_search(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SEND_UNSENT_LOG
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SEND_UNSENT_LOG
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_send_unsent_log(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SESSION
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SESSION
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_session(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_PLAYED
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_set_played(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_PREFERENCES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_PREFERENCES_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_set_preferences_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_REMOTE_HOOKS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SET_REMOTE_HOOKS
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_set_remote_hooks(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SIGN_IN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SIGN_IN
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_sign_in(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SIGN_OUT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SIGN_OUT
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_sign_out(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SLEEP_TIMER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SLEEP_TIMER
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_sleep_timer(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_UNLOCK_WITH_PASSWORD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_COREAPP_UNLOCK_WITH_PASSWORD
uint16_t uniffi_jellymc_ffi_checksum_method_coreapp_unlock_with_password(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_BASE_URL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_BASE_URL
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_base_url(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_PLAY
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_play(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_REMOTE_SESSIONS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_REMOTE_SESSIONS_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_remote_sessions_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_SEND_LOG
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_SEND_LOG
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_send_log(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_TOKEN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_TOKEN
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_token(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_USER_ID
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORECLIENT_USER_ID
uint16_t uniffi_jellymc_ffi_checksum_method_coreclient_user_id(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_PLAY
uint16_t uniffi_jellymc_ffi_checksum_method_remotehooks_play(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_MESSAGE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_MESSAGE
uint16_t uniffi_jellymc_ffi_checksum_method_remotehooks_message(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_COMMAND
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEHOOKS_COMMAND
uint16_t uniffi_jellymc_ffi_checksum_method_remotehooks_command(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CHANGELISTENER_CHANGED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CHANGELISTENER_CHANGED
uint16_t uniffi_jellymc_ffi_checksum_method_changelistener_changed(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSINK_FINISHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSINK_FINISHED
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsink_finished(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSINK_PROGRESSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSINK_PROGRESSED
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsink_progressed(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_ATTACH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_ATTACH
uint16_t uniffi_jellymc_ffi_checksum_method_downloaderbridge_attach(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_START
uint16_t uniffi_jellymc_ffi_checksum_method_downloaderbridge_start(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_CANCEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_CANCEL
uint16_t uniffi_jellymc_ffi_checksum_method_downloaderbridge_cancel(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_RUNNING_IDS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADERBRIDGE_RUNNING_IDS
uint16_t uniffi_jellymc_ffi_checksum_method_downloaderbridge_running_ids(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_PLAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_PLAY
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_play(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_PAUSE
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_pause(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SEEK
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_seek(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SET_RATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SET_RATE
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_set_rate(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SELECT_AUDIO
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SELECT_AUDIO
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_select_audio(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SELECT_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_SELECT_SUBTITLE
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_select_subtitle(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_PLAYERBRIDGE_STOP
uint16_t uniffi_jellymc_ffi_checksum_method_playerbridge_stop(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_READ
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_READ
uint16_t uniffi_jellymc_ffi_checksum_method_secretbridge_read(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_WRITE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_WRITE
uint16_t uniffi_jellymc_ffi_checksum_method_secretbridge_write(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_DELETE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SECRETBRIDGE_DELETE
uint16_t uniffi_jellymc_ffi_checksum_method_secretbridge_delete(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SUBSCRIPTION_CANCEL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SUBSCRIPTION_CANCEL
uint16_t uniffi_jellymc_ffi_checksum_method_subscription_cancel(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_CUE_COUNT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_CUE_COUNT
uint16_t uniffi_jellymc_ffi_checksum_method_captionsobject_cue_count(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_FIRST_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_FIRST_START
uint16_t uniffi_jellymc_ffi_checksum_method_captionsobject_first_start(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_TEXT_AT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CAPTIONSOBJECT_TEXT_AT
uint16_t uniffi_jellymc_ffi_checksum_method_captionsobject_text_at(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_download(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD_ALL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD_ALL
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_download_all(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD_FOR_PLAYER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_DOWNLOAD_FOR_PLAYER
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_download_for_player(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_RECORDS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_RECORDS_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_records_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_REMOVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_REMOVE
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_remove(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_RETRY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_RETRY
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_retry(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_ROOT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_ROOT
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_root(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_TOTAL_BYTES
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_DOWNLOADSOBJECT_TOTAL_BYTES
uint16_t uniffi_jellymc_ffi_checksum_method_downloadsobject_total_bytes(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_BROWSE_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_BROWSE_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_genresobject_browse_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_GENRES_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_GENRES_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_genresobject_genres_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_genresobject_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_GENRESOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_genresobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_LOAD_HOME_SETTINGS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_LOAD_HOME_SETTINGS
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_load_home_settings(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_OFFLINE_ROWS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_OFFLINE_ROWS_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_offline_rows_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_REPLACE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_REPLACE
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_replace(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_RESET
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_RESET
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_reset(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SET_ON_HOME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SET_ON_HOME
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_set_on_home(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_HOMEOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_homeobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SET_EPISODE_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SET_EPISODE_PLAYED
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_set_episode_played(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SHUFFLED_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SHUFFLED_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_shuffled_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_TOGGLE_FAVORITE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_TOGGLE_FAVORITE
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_toggle_favorite(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_TOGGLE_PLAYED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_ITEMOBJECT_TOGGLE_PLAYED
uint16_t uniffi_jellymc_ffi_checksum_method_itemobject_toggle_played(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_ACTIVE_FILTERS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_ACTIVE_FILTERS
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_active_filters(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_BROWSE_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_BROWSE_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_browse_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_CLEAR_FILTERS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_CLEAR_FILTERS
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_clear_filters(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_INDEX_OF
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_INDEX_OF
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_index_of(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD_MORE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD_MORE
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_load_more(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD_THROUGH
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_LOAD_THROUGH
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_load_through(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_DESCENDING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_DESCENDING
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_set_descending(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_NARROWING_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_NARROWING_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_set_narrowing_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_SORT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SET_SORT
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_set_sort(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SHUFFLED_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SHUFFLED_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_shuffled_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_STYLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_STYLE
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_style(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_TITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LIBRARYOBJECT_TITLE
uint16_t uniffi_jellymc_ffi_checksum_method_libraryobject_title(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_ATTEMPT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_ATTEMPT
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_attempt(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_BECAME_ACTIVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_BECAME_ACTIVE
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_became_active(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_BECAME_INACTIVE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_BECAME_INACTIVE
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_became_inactive(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_CHECK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_CHECK
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_check(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_ENTERED_BACKGROUND
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_ENTERED_BACKGROUND
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_entered_background(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_LOCK_NOW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_LOCK_NOW
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_lock_now(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SET_DELAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SET_DELAY
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_set_delay(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SET_PIN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SET_PIN
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_set_pin(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_TURN_OFF
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_TURN_OFF
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_turn_off(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_WAIT_UNTIL
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_WAIT_UNTIL
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_wait_until(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_WENT_AWAY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_LOCKOBJECT_WENT_AWAY
uint16_t uniffi_jellymc_ffi_checksum_method_lockobject_went_away(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_LOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_LOAD
uint16_t uniffi_jellymc_ffi_checksum_method_recommendedobject_load(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_recommendedobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_RECOMMENDEDOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_recommendedobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_FOLLOW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_FOLLOW
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_follow(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_IS_PAUSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_IS_PAUSED
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_is_paused(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_NEXT
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_next(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_POSITION_AT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_POSITION_AT
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_position_at(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SEEK
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_seek(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SET_ON_SCREEN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SET_ON_SCREEN
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_set_on_screen(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SKIP
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_skip(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_START
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_start(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_STOP
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_stop(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_STOP_PLAYBACK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_STOP_PLAYBACK
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_stop_playback(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_TOGGLE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_REMOTEOBJECT_TOGGLE_PAUSE
uint16_t uniffi_jellymc_ffi_checksum_method_remoteobject_toggle_pause(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_CLEAR_RECENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_CLEAR_RECENT
uint16_t uniffi_jellymc_ffi_checksum_method_searchobject_clear_recent(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_REMEMBER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_REMEMBER
uint16_t uniffi_jellymc_ffi_checksum_method_searchobject_remember(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SET_QUERY
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SET_QUERY
uint16_t uniffi_jellymc_ffi_checksum_method_searchobject_set_query(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SNAPSHOT_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SNAPSHOT_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_searchobject_snapshot_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SEARCHOBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_searchobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPHOOKS_FIRED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPHOOKS_FIRED
uint16_t uniffi_jellymc_ffi_checksum_method_sleephooks_fired(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_CHOICE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_CHOICE
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_choice(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_DEADLINE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_DEADLINE
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_deadline(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_ITEM_ENDED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_ITEM_ENDED
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_item_ended(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_ON_FIRE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_ON_FIRE
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_on_fire(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_SET
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_SET
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_set(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SLEEPTIMEROBJECT_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_sleeptimerobject_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_CANCEL_COUNTDOWN
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_CANCEL_COUNTDOWN
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_cancel_countdown(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_DETAILS_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_DETAILS_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_details_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_DISMISS_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_DISMISS_SKIP
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_dismiss_skip(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_END
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_END
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_end(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_HANDLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_HANDLE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_handle(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_ITEM_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_ITEM_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_item_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_LOG_NAME
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_LOG_NAME
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_log_name(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PLAY_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PLAY_NEXT
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_play_next(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PREVIEW_JSON
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PREVIEW_JSON
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_preview_json(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PROGRESS
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_PROGRESS
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_progress(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_RELOAD
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_RELOAD
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_reload(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_RETRY_WITH_TRANSCODE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_RETRY_WITH_TRANSCODE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_retry_with_transcode(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SEEK
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SEEK
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_seek(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SELECT_AUDIO
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SELECT_AUDIO
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_select_audio(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SELECT_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SELECT_SUBTITLE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_select_subtitle(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_MAX_BITRATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_MAX_BITRATE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_set_max_bitrate(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_PAUSED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_PAUSED
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_set_paused(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_RATE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SET_RATE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_set_rate(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_skip(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP_CHAPTER
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP_CHAPTER
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_skip_chapter(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP_SEGMENT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SKIP_SEGMENT
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_skip_segment(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_START
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_START
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_start(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_STOP
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_STOP
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_stop(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SUBSCRIBE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SUBSCRIBE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_subscribe(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SUBTITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_SUBTITLE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_subtitle(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_TITLE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_TITLE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_title(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_TOGGLE_PAUSE
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_CORESESSION_TOGGLE_PAUSE
uint16_t uniffi_jellymc_ffi_checksum_method_coresession_toggle_pause(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SESSIONHOOKS_PLAY_NEXT
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SESSIONHOOKS_PLAY_NEXT
uint16_t uniffi_jellymc_ffi_checksum_method_sessionhooks_play_next(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SESSIONHOOKS_FINISHED
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_METHOD_SESSIONHOOKS_FINISHED
uint16_t uniffi_jellymc_ffi_checksum_method_sessionhooks_finished(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_CONSTRUCTOR_COREAPP_NEW
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_CONSTRUCTOR_COREAPP_NEW
uint16_t uniffi_jellymc_ffi_checksum_constructor_coreapp_new(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_CONSTRUCTOR_CAPTIONSOBJECT_PARSING
#define UNIFFI_FFIDEF_UNIFFI_JELLYMC_FFI_CHECKSUM_CONSTRUCTOR_CAPTIONSOBJECT_PARSING
uint16_t uniffi_jellymc_ffi_checksum_constructor_captionsobject_parsing(void
    
);
#endif
#ifndef UNIFFI_FFIDEF_FFI_JELLYMC_FFI_UNIFFI_CONTRACT_VERSION
#define UNIFFI_FFIDEF_FFI_JELLYMC_FFI_UNIFFI_CONTRACT_VERSION
uint32_t ffi_jellymc_ffi_uniffi_contract_version(void
    
);
#endif

