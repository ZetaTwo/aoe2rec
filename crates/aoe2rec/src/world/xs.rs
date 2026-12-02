//! The XS script runtime: symbols, sources, rules, functions and data.

use super::shapes::{NulString32, NulStringI32, SigString};
use super::BUILD_188329;
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_1416b3320` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsActivationRecordVersion {
    /// game: `&msLoadVersion`
    /// read at 0x1416b33f1
    pub ms_load_version: u32,
}

/// Read by `FUN_1416e41e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsDataVersion {
    /// game: `&msLoadVersion`
    /// read at 0x1416e42df
    pub ms_load_version: u32,
}

/// Read by `FUN_1416e4530` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsDataVersion2 {
    /// game: `&msLoadVersion`
    /// read at 0x1416e462f
    pub ms_load_version: u32,
}

/// Read by `FUN_14174d040` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsVariableEntryVersion {
    /// game: `&msLoadVersion`
    /// read at 0x14174d111
    pub ms_load_version: u32,
}

impl Default for XsVariableEntryVersion {
    fn default() -> Self {
        Self { ms_load_version: 2 }
    }
}

/// Read by `FUN_1416f1ee0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsFileEntryVersion {
    /// game: `&msLoadVersion`
    /// read at 0x1416f1fb1
    pub ms_load_version: u32,
}

/// Read by `FUN_1416fcb10` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsFunctionEntryVersion {
    /// game: `&msLoadVersion`
    /// read at 0x1416fcbe1
    pub ms_load_version: u32,
}

impl Default for XsFunctionEntryVersion {
    fn default() -> Self {
        Self { ms_load_version: 2 }
    }
}

/// Read by `FUN_141734cf0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsSymbolTableVersion {
    /// game: `&msLoadVersion`
    /// read at 0x141734dc1
    pub ms_load_version: u32,
}

impl Default for XsSymbolTableVersion {
    fn default() -> Self {
        Self { ms_load_version: 1 }
    }
}

/// Read by `FUN_141735010` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsSymbolTableVersion2 {
    /// game: `&msLoadVersion`
    /// read at 0x1417350de
    pub ms_load_version: u32,
}

impl Default for XsSymbolTableVersion2 {
    fn default() -> Self {
        Self { ms_load_version: 1 }
    }
}

/// Read by `FUN_14173ae90` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsSyscallEntryVersion {
    /// game: `&msLoadVersion`
    /// read at 0x14173af61
    pub ms_load_version: u32,
}

impl Default for XsSyscallEntryVersion {
    fn default() -> Self {
        Self { ms_load_version: 2 }
    }
}

/// Read by `FUN_14174c300` (`xsvariableentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsVariableEntry {
    /// game: `&mSymbolID`
    /// helper 0x140a91060
    pub symbol_id: i32,
    /// game: `&mType`
    /// helper 0x140a91060
    pub kind: i32,
    /// game: `&mModifiers`
    /// helper 0x140c94e10
    pub modifiers: u8,
    /// game: `&dataLength`
    /// read at 0x14174c93c
    pub data_length: i32,
    /// game: `(BYTE*)(mData+sizeof(int32_t))`
    /// helper 0x140c94660
    #[br(if((kind == 16) || (kind == 64)), count = data_length.max(0) as usize)]
    #[bw(assert(datasizeofint32_t.as_ref().is_none_or(|v| v.len() == (*data_length).max(0) as usize)))]
    #[bw(assert(datasizeofint32_t.is_some() == (((*kind) == 16) || ((*kind) == 64))))]
    pub datasizeofint32_t: Option<Vec<u8>>,
    /// game: `(BYTE*)mData`
    /// helper 0x140c94660
    #[br(if(!((kind == 16) || (kind == 64))), count = data_length.max(0) as usize)]
    #[bw(assert(data.as_ref().is_none_or(|v| v.len() == (*data_length).max(0) as usize)))]
    #[bw(assert(data.is_some() == (!(((*kind) == 16) || ((*kind) == 64)))))]
    pub data: Option<Vec<u8>>,
}

/// Read by `FUN_141739d30` (`xssyscallentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSyscallEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mSymbolID`
    /// helper 0x140a91060
    pub symbol_id: i32,
    /// game: `&mReturnType`
    /// read at 0x14173a1b1
    pub return_kind: u8,
    /// game: `&mContext`
    /// read at 0x14173a673
    pub context: u8,
    /// game: `&mCallerContext`
    /// helper 0x140a91060
    pub caller_context: i32,
    /// game: `&numberParameters`
    /// read at 0x14173aae9
    #[br(temp)]
    #[bw(try_calc = u32::try_from(xs_variable_entry.len()))]
    number_parameters: u32,
    /// unnamed in the binary
    /// read by 0x14174c300
    #[br(count = number_parameters as usize, args { inner: (ver,) })]
    pub xs_variable_entry: Vec<XsVariableEntry>,
}

/// Read by `FUN_141732ca0` (`xssymboltable.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSymbol {
    /// game: `mSymbol`, behind `&symbolLength` (read at 0x141732d7f; helper 0x14092a340)
    ///
    /// aoe2rec: genie's `symbol_length` and `symbol` (length + 1 bytes when the length is not
    /// 0) as one string; the length is the text's.
    pub symbol: NulString32,
    /// game: `&mType`
    /// helper 0x140c94e10
    pub kind: u8,
    /// game: `&mValue`
    /// helper 0x140a91060
    pub value: i32,
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSymbolTableEntry1 {
    /// game: `&entryCount`
    /// read at 0x141734805
    #[br(temp)]
    #[bw(try_calc = i32::try_from(bxs_symbol.len()))]
    entry_count: i32,
    /// unnamed in the binary
    /// read by 0x141732ca0
    #[br(count = entry_count.max(0) as usize, args { inner: (ver,) })]
    pub bxs_symbol: Vec<BxsSymbol>,
}

/// Read by `FUN_141733980` (`xssymboltable.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSymbolTable {
    /// game: `&mHashTableSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(hash_table.len()))]
    hash_table_size: i32,
    /// game: `&mNumberSymbols`
    /// helper 0x140a91060
    pub number_symbols: i32,
    /// game: `&mCaseSensitive`
    /// read at 0x141733e32
    pub case_sensitive: u8,
    /// game: `&mInvalidValue`
    /// helper 0x140a91060
    pub invalid_value: i32,
    /// game: `&mInvalidType`
    /// helper 0x140c94e10
    pub invalid_kind: u8,
    /// a loop of 2 reads; named after its count `hash_table_size`
    #[br(count = hash_table_size.max(0) as usize, args { inner: (ver,) })]
    pub hash_table: Vec<BxsSymbolTableEntry1>,
}

/// Read by `FUN_14173fde0` (`xssyscallmodule.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSyscallModule {
    /// game: `&version`
    /// read at 0x14173fee0
    pub version: u32,
    /// unnamed in the binary
    /// read by 0x1416b3320
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_activation_record_version.is_some() == (!((*version) < 2))))]
    pub xs_activation_record_version: Option<Box<XsActivationRecordVersion>>,
    /// unnamed in the binary
    /// read by 0x1416e41e0
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_data_version.is_some() == (!((*version) < 2))))]
    pub xs_data_version: Option<Box<XsDataVersion>>,
    /// unnamed in the binary
    /// read by 0x1416e4530
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_data_version2.is_some() == (!((*version) < 2))))]
    pub xs_data_version2: Option<Box<XsDataVersion2>>,
    /// unnamed in the binary
    /// read by 0x14174d040
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_variable_entry_version.is_some() == (!((*version) < 2))))]
    pub xs_variable_entry_version: Option<Box<XsVariableEntryVersion>>,
    /// unnamed in the binary
    /// read by 0x1416f1ee0
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_file_entry_version.is_some() == (!((*version) < 2))))]
    pub xs_file_entry_version: Option<Box<XsFileEntryVersion>>,
    /// unnamed in the binary
    /// read by 0x1416fcb10
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_function_entry_version.is_some() == (!((*version) < 2))))]
    pub xs_function_entry_version: Option<Box<XsFunctionEntryVersion>>,
    /// unnamed in the binary
    /// read by 0x141734cf0
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_symbol_table_version.is_some() == (!((*version) < 2))))]
    pub xs_symbol_table_version: Option<Box<XsSymbolTableVersion>>,
    /// unnamed in the binary
    /// read by 0x141735010
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_symbol_table_version2.is_some() == (!((*version) < 2))))]
    pub xs_symbol_table_version2: Option<Box<XsSymbolTableVersion2>>,
    /// unnamed in the binary
    /// read by 0x14173ae90
    #[br(if(!(version < 2)), args(ver))]
    #[bw(assert(xs_syscall_entry_version.is_some() == (!((*version) < 2))))]
    pub xs_syscall_entry_version: Option<Box<XsSyscallEntryVersion>>,
    /// game: `&numberSyscalls`
    /// read at 0x1417408b1
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bxs_syscall_entry.len()))]
    number_syscalls: u32,
    /// unnamed in the binary
    /// read by 0x141739d30
    #[br(count = number_syscalls as usize, args { inner: (ver,) })]
    pub bxs_syscall_entry: Vec<BxsSyscallEntry>,
    /// unnamed in the binary
    /// read by 0x141733980
    #[br(args(ver))]
    pub bxs_symbol_table: BxsSymbolTable,
    /// game: `&mCaseSensitive`
    /// helper 0x140ccd170
    pub case_sensitive: u8,
    /// game: `&mAddSymbols`
    /// helper 0x140ccd170
    #[br(if(!(version == 0)))]
    #[bw(assert(add_symbols.is_some() == (!((*version) == 0))))]
    pub add_symbols: Option<u8>,
    /// game: `&mStoreHelp`
    /// helper 0x140ccd170
    #[br(if(!(version == 0)))]
    #[bw(assert(store_help.is_some() == (!((*version) == 0))))]
    pub store_help: Option<u8>,
}

/// Read by `FUN_1416f0f00` (`xsfileentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsFileEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `mFilename`, behind `&mFilenameLength` (helpers 0x140a91060, 0x14092a340)
    ///
    /// aoe2rec: genie's `filename_length` and `filename` (length + 1 bytes when the length is
    /// positive) as one string; the length is the text's.
    pub filename: NulStringI32,
    /// game: `mSource`, behind `&mSourceLength` (helpers 0x140a91060, 0x14092a340)
    ///
    /// aoe2rec: genie's `source_length` and `source` (length + 1 bytes when the length is
    /// positive) as one string; the length is the text's.
    pub source: NulStringI32,
    /// game: `&numberSourceLines`
    /// read at 0x1416f19f2
    #[br(temp)]
    #[bw(try_calc = i32::try_from(source_lines.len()))]
    number_source_lines: i32,
    /// game: `(int32_t*)mSourceLines`
    /// helper 0x140c68f90
    #[br(count = number_source_lines.max(0) as usize)]
    pub source_lines: Vec<i32>,
}

/// Read by `FUN_14172bb40` (`xssource.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsSource {
    /// game: `&version`
    /// read at 0x14172bd0c
    pub version: u32,
    /// game: `&numberFiles`
    /// read at 0x14172bf6e
    #[br(temp)]
    #[bw(try_calc = u32::try_from(xs_file_entry.len()))]
    number_files: u32,
    /// unnamed in the binary
    /// read by 0x1416f0f00
    #[br(count = number_files as usize, args { inner: (ver,) })]
    pub xs_file_entry: Vec<XsFileEntry>,
    /// unnamed in the binary
    /// read by 0x141733980
    #[br(args(ver))]
    pub bxs_symbol_table: BxsSymbolTable,
    /// game: `&mCodeSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(code.len()))]
    code_size: i32,
    /// game: `mCode`
    /// helper 0x1417293a0
    #[br(count = code_size.max(0) as usize)]
    pub code: Vec<u8>,
}

/// Read by `FUN_14170c7d0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsRuleEntryVersion {
    /// game: `&msLoadVersion`
    /// read at 0x14170c8cf
    pub ms_load_version: u32,
}

impl Default for XsRuleEntryVersion {
    fn default() -> Self {
        Self { ms_load_version: 1 }
    }
}

/// Read by `FUN_14170ca50` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsRuleEntryVersion2 {
    /// game: `&msLoadVersion`
    /// read at 0x14170cb4f
    pub ms_load_version: u32,
}

/// Read by `FUN_14170a7e0` (`xsruleentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsRuleEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mFunctionID`
    /// helper 0x140a91060
    pub function_id: i32,
    /// game: `&mPriority`
    /// helper 0x140a91060
    pub priority: i32,
    /// game: `&mMinInterval`
    /// helper 0x140b4b760
    pub min_interval: u32,
    /// game: `&mMaxInterval`
    /// helper 0x140b4b760
    pub max_interval: u32,
    /// game: `&mLastExecuteTime`
    /// helper 0x140b4b760
    pub last_execute_time: u32,
    /// game: `&mActive`
    /// helper 0x140ccd170
    pub active: u8,
    /// game: `&mRunImmediately`
    /// helper 0x140ccd170
    pub run_immediately: u8,
    /// game: `&numberGroups`
    /// read at 0x14170b7bc
    #[br(temp)]
    #[bw(try_calc = u32::try_from(groups.len()))]
    number_groups: u32,
    /// game: `(int32_t*)mGroups`
    /// helper 0x140c68f90
    #[br(count = number_groups as usize)]
    pub groups: Vec<i32>,
}

/// Read by `FUN_14170bcb0` (`xsruleentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsRuleGroupEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mSymbolID`
    /// helper 0x140a91060
    pub symbol_id: i32,
    /// game: `&mActive`
    /// helper 0x140ccd170
    pub active: u8,
    /// game: `&numberRules`
    /// read at 0x14170c317
    #[br(temp)]
    #[bw(try_calc = u32::try_from(rules.len()))]
    number_rules: u32,
    /// game: `(int32_t*)mRules`
    /// helper 0x140c68f90
    #[br(count = number_rules as usize)]
    pub rules: Vec<i32>,
}

/// Read by `FUN_1417120a0` (`xsrulemodule.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsRuleModule {
    /// game: `&version`
    /// read at 0x1417121bb
    pub version: u32,
    /// unnamed in the binary
    /// read by 0x14170c7d0
    #[br(args(ver))]
    pub xs_rule_entry_version: XsRuleEntryVersion,
    /// unnamed in the binary
    /// read by 0x14170ca50
    #[br(args(ver))]
    pub xs_rule_entry_version2: XsRuleEntryVersion2,
    /// game: `&numberRules`
    /// read at 0x141712614
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bxs_rule_entry.len()))]
    number_rules: u32,
    /// unnamed in the binary
    /// read by 0x14170a7e0
    #[br(count = number_rules as usize, args { inner: (ver,) })]
    pub bxs_rule_entry: Vec<BxsRuleEntry>,
    /// game: `&numberSortedRules`
    /// read at 0x1417129ff
    #[br(temp)]
    #[bw(try_calc = u32::try_from(rule_id.len()))]
    number_sorted_rules: u32,
    /// game: `&ruleID`
    /// read at 0x141712ddb
    #[br(count = number_sorted_rules as usize)]
    pub rule_id: Vec<u32>,
    /// game: `&numberRuleGroups`
    /// read at 0x141712fa8
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bxs_rule_group_entry.len()))]
    number_rule_groups: u32,
    /// unnamed in the binary
    /// read by 0x14170bcb0
    #[br(count = number_rule_groups as usize, args { inner: (ver,) })]
    pub bxs_rule_group_entry: Vec<BxsRuleGroupEntry>,
    /// game: `&mNextSortedRuleIndex`
    /// helper 0x140a91060
    pub next_sorted_rule_index: i32,
}

/// Read by `FUN_1416fb1d0` (`xsfunctionentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsFunctionEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mSymbolID`
    /// helper 0x140a91060
    pub symbol_id: i32,
    /// game: `&mFileID`
    /// helper 0x140a91060
    pub file_id: i32,
    /// game: `&mLineNumber`
    /// helper 0x140a91060
    pub line_number: i32,
    /// game: `&mReturnType`
    /// helper 0x140c94e10
    pub return_kind: u8,
    /// game: `&mCodeOffset`
    /// helper 0x140a91060
    pub code_offset: i32,
    /// game: `&mNumberParameters`
    /// helper 0x140c94e10
    pub number_parameters: u8,
    /// game: `&numberVariables`
    /// read at 0x1416fc4f8
    #[br(temp)]
    #[bw(try_calc = u32::try_from(xs_variable_entry.len()))]
    number_variables: u32,
    /// unnamed in the binary
    /// read by 0x14174c300
    #[br(count = number_variables as usize, args { inner: (ver,) })]
    pub xs_variable_entry: Vec<XsVariableEntry>,
    /// game: `&mMutable`
    /// read at 0x1416fc87d
    pub mutable: u8,
}

/// Read by `FUN_141748b30` (`xsuserclassentry.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsUserClassEntry {
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mSymbolID`
    /// helper 0x140a91060
    pub symbol_id: i32,
    /// game: `&numberVariables`
    /// read at 0x141748fa6
    #[br(temp)]
    #[bw(try_calc = u32::try_from(xs_variable_entry.len()))]
    number_variables: u32,
    /// unnamed in the binary
    /// read by 0x14174c300
    #[br(count = number_variables as usize, args { inner: (ver,) })]
    pub xs_variable_entry: Vec<XsVariableEntry>,
}

/// Read by `FUN_1416e2ab0` (`xsdata.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsEvent {
    /// game: `&mFunctionID`
    /// helper 0x140a91060
    pub function_id: i32,
    /// game: `&mParameter`
    /// helper 0x140a91060
    pub parameter: i32,
}

/// Read by `FUN_1416b25b0` (`xsactivationrecord.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct XsActivationRecord {
    /// game: `&mFunctionID`
    /// helper 0x140a91060
    pub function_id: i32,
    /// game: `&mStack`
    /// helper 0x140a91060
    pub stack: i32,
    /// game: `&mHeap`
    /// helper 0x140a91060
    pub heap: i32,
    /// game: `&mPC`
    /// helper 0x140a91060
    pub pc: i32,
    /// game: `&mLineNumber`
    /// helper 0x140a91060
    pub line_number: i32,
    /// game: `&mBreakpoint`
    /// helper 0x140ccd170
    pub breakpoint: u8,
    /// game: `&mStepOverBreakpoint`
    /// helper 0x140ccd170
    pub step_over_breakpoint: u8,
}

/// Read by `FUN_1416db640` (`xsdata.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsBreakpoint {
    /// game: `&mFileID`
    /// helper 0x140a91060
    pub file_id: i32,
    /// game: `&mLineNumber`
    /// helper 0x140a91060
    pub line_number: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry1 {
    /// game: `mOutput[i]`
    /// read by 0x140ed8050, a routine of one read; named by the save's write in the same place (0x1416e4fa0, write at 0x141310c13)
    pub output: SigString,
    /// game: `&mOutputColors[i].r`
    /// helper 0x140a91160
    pub output_colors_r: f32,
    /// game: `&mOutputColors[i].g`
    /// helper 0x140a91160
    pub output_colors_g: f32,
    /// game: `&mOutputColors[i].b`
    /// helper 0x140a91160
    pub output_colors_b: f32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry2 {
    /// game: `&(info->mName)`
    /// read by 0x140ed8050, a routine of one read
    pub info_name: SigString,
    /// game: `&info->mArrayID`
    /// helper 0x140a91060
    pub info_array_id: i32,
    /// game: `&info->mArrayType`
    /// helper 0x140a91060
    pub info_array_kind: i32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry3 {
    /// game: `&length2`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(array_get_data.len()))]
    length2: i32,
    /// game: `array->getData()`
    /// helper 0x140c68f90
    #[br(count = length2.max(0) as usize)]
    pub array_get_data: Vec<i32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry4 {
    /// game: `&length2`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(array_get_data.len()))]
    length2: i32,
    /// game: `array->getData()`
    /// helper 0x1416c35e0
    #[br(count = length2.max(0) as usize)]
    pub array_get_data: Vec<i32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry5 {
    /// game: `&length2`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(array_get_data.len()))]
    length2: i32,
    /// game: `array->getData()`
    /// helper 0x1416c3960
    #[br(count = length2.max(0) as usize)]
    pub array_get_data: Vec<u8>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry6 {
    /// game: `array->getNumber()`
    /// helper 0x140a91060; read into the temporary `&count`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp_str.len()))]
    array_get_number: i32,
    /// game: `&tempStr`
    /// read by 0x140ed8050, a routine of one read
    #[br(count = array_get_number.max(0) as usize)]
    pub temp_str: Vec<SigString>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry7 {
    /// game: `array->getNumber()`
    /// helper 0x140a91060; read into the temporary `&count`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(array_getj.len()))]
    array_get_number: i32,
    /// game: `array->get(j)`
    /// read at 0x1416e1b7c into the temporary `tempVector`; named by the save's write in the same place (0x1416e4fa0, write at 0x1416ea960)
    #[br(count = array_get_number.max(0) as usize)]
    pub array_getj: Vec<[u8; 12]>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct BxsDataEntry8 {
    /// game: `&type`
    /// helper 0x140a91060
    pub kind: i32,
    /// game: `&size`
    /// helper 0x140a91060
    pub size: i32,
    /// game: `&length`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(user_heap.len()))]
    length: i32,
    /// game: `&refCount`
    /// helper 0x140a91060
    pub ref_count: i32,
    /// game: `mUserHeap[i]`
    /// helper 0x140c94660
    #[br(count = length.max(0) as usize)]
    pub user_heap: Vec<u8>,
}

/// Read by `FUN_1416dbab0` (`xsdata.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsData {
    /// game: `&version`
    /// read at 0x1416dbbca
    pub version: u32,
    /// unnamed in the binary
    /// read by 0x1417120a0
    #[br(args(ver))]
    pub bxs_rule_module: BxsRuleModule,
    /// game: `&mID`
    /// helper 0x140a91060
    pub id: i32,
    /// game: `&mName`
    /// read by 0x140ed8050, a routine of one read
    pub name: SigString,
    /// game: `&numberFunctions`
    /// read at 0x1416dc2fc
    #[br(temp)]
    #[bw(try_calc = u32::try_from(bxs_function_entry.len()))]
    number_functions: u32,
    /// unnamed in the binary
    /// read by 0x1416fb1d0
    #[br(count = number_functions as usize, args { inner: (ver,) })]
    pub bxs_function_entry: Vec<BxsFunctionEntry>,
    /// game: `&numberVariables`
    /// read at 0x1416dc654
    #[br(temp)]
    #[bw(try_calc = u32::try_from(xs_variable_entry.len()))]
    number_variables: u32,
    /// unnamed in the binary
    /// read by 0x14174c300
    #[br(count = number_variables as usize, args { inner: (ver,) })]
    pub xs_variable_entry: Vec<XsVariableEntry>,
    /// game: `&numberExportedVariables`
    /// read at 0x1416dcb3b
    #[br(temp)]
    #[bw(try_calc = u32::try_from(exported_variables.len()))]
    number_exported_variables: u32,
    /// game: `(int32_t*)mExportedVariables`
    /// helper 0x140c68f90
    #[br(count = number_exported_variables as usize)]
    pub exported_variables: Vec<i32>,
    /// game: `&numberUserClasses`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(bxs_user_class_entry.len()))]
    number_user_classes: i32,
    /// unnamed in the binary
    /// read by 0x141748b30
    #[br(count = number_user_classes.max(0) as usize, args { inner: (ver,) })]
    pub bxs_user_class_entry: Vec<BxsUserClassEntry>,
    /// game: `&numberEvents`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(bxs_event.len()))]
    number_events: i32,
    /// unnamed in the binary
    /// read by 0x1416e2ab0
    #[br(count = number_events.max(0) as usize, args { inner: (ver,) })]
    pub bxs_event: Vec<BxsEvent>,
    /// game: `&stackSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(stack.len()))]
    stack_size: i32,
    /// game: `(int32_t*)mStack`
    /// helper 0x140c68f90
    #[br(count = stack_size.max(0) as usize)]
    pub stack: Vec<i32>,
    /// game: `&heapSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(heap.len()))]
    heap_size: i32,
    /// game: `(BYTE*)mHeap`
    /// helper 0x140c94660
    #[br(count = heap_size.max(0) as usize)]
    pub heap: Vec<u8>,
    /// game: `&mInterpretCounter`
    /// helper 0x140a91060
    pub interpret_counter: i32,
    /// game: `&mMainFunctionID`
    /// helper 0x140a91060
    pub main_function_id: i32,
    /// game: `&callStackSize`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(xs_activation_record.len()))]
    call_stack_size: i32,
    /// unnamed in the binary
    /// read by 0x1416b25b0
    #[br(count = call_stack_size.max(0) as usize, args { inner: (ver,) })]
    pub xs_activation_record: Vec<XsActivationRecord>,
    /// game: `&mCurrentRuleID`
    /// helper 0x140a91060
    pub current_rule_id: i32,
    /// game: `&mInfiniteLoopPCJumpValue`
    /// helper 0x140a91060
    pub infinite_loop_pc_jump_value: i32,
    /// game: `&mInfiniteLoopPCJumpCount`
    /// helper 0x140a91060
    pub infinite_loop_pc_jump_count: i32,
    /// game: `&mInfiniteLoopLimit`
    /// helper 0x140a91060
    pub infinite_loop_limit: i32,
    /// game: `&mInfiniteRecursionLimit`
    /// helper 0x140a91060
    pub infinite_recursion_limit: i32,
    /// game: `&numberBreakpoints`
    /// helper 0x140a91060
    #[br(temp)]
    #[bw(try_calc = i32::try_from(bxs_breakpoint.len()))]
    number_breakpoints: i32,
    /// unnamed in the binary
    /// read by 0x1416db640
    #[br(count = number_breakpoints.max(0) as usize, args { inner: (ver,) })]
    pub bxs_breakpoint: Vec<BxsBreakpoint>,
    /// game: `&mBreakpointGo`
    /// helper 0x140a91060
    pub breakpoint_go: i32,
    /// game: `&mBreakNow`
    /// helper 0x140ccd170
    pub break_now: u8,
    /// game: `&mCurrentTime`
    /// helper 0x140b4b760
    pub current_time: u32,
    /// game: `&mReadyToExecute`
    /// helper 0x140ccd170
    pub ready_to_execute: u8,
    /// game: `&hasOutput`
    /// helper 0x140ccd170
    pub has_output: u8,
    /// game: `mOutput.getNumber()`
    /// helper 0x140a91060; read into the temporary `&num`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(has_output == 1))]
    #[bw(try_calc = output.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    output_get_number: Option<i32>,
    /// a loop of 4 reads; named after its count `output_get_number`
    #[br(if(has_output == 1), count = output_get_number.unwrap_or_default().max(0) as usize)]
    #[bw(assert(output.is_some() == ((*has_output) == 1)))]
    pub output: Option<Vec<BxsDataEntry1>>,
    /// game: `&mOutputLineNumber`
    /// helper 0x140a91060
    #[br(if(has_output == 1))]
    #[bw(assert(output_line_number.is_some() == ((*has_output) == 1)))]
    pub output_line_number: Option<i32>,
    /// game: `mArrayInfos.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = array_infos.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    array_infos_get_number: Option<i32>,
    /// game: `mArrayInfos`
    /// a loop of 3 reads; named by the save's write in the same place (0x1416e4fa0)
    #[br(if(version > 1), count = array_infos_get_number.unwrap_or_default() as usize)]
    #[bw(assert(array_infos.is_some() == ((*version) > 1)))]
    pub array_infos: Option<Vec<BxsDataEntry2>>,
    /// game: `mIntegerArrays.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = integer_arrays.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    integer_arrays_get_number: Option<i32>,
    /// a loop of 2 reads; named after its count `integer_arrays_get_number`
    #[br(if(version > 1), count = integer_arrays_get_number.unwrap_or_default() as usize)]
    #[bw(assert(integer_arrays.is_some() == ((*version) > 1)))]
    pub integer_arrays: Option<Vec<BxsDataEntry3>>,
    /// game: `mFloatArrays.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = float_arrays.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    float_arrays_get_number: Option<i32>,
    /// a loop of 2 reads; named after its count `float_arrays_get_number`
    #[br(if(version > 1), count = float_arrays_get_number.unwrap_or_default() as usize)]
    #[bw(assert(float_arrays.is_some() == ((*version) > 1)))]
    pub float_arrays: Option<Vec<BxsDataEntry4>>,
    /// game: `mBoolArrays.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = bool_arrays.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    bool_arrays_get_number: Option<i32>,
    /// a loop of 2 reads; named after its count `bool_arrays_get_number`
    #[br(if(version > 1), count = bool_arrays_get_number.unwrap_or_default() as usize)]
    #[bw(assert(bool_arrays.is_some() == ((*version) > 1)))]
    pub bool_arrays: Option<Vec<BxsDataEntry5>>,
    /// game: `mStringArrays.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = string_arrays.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    string_arrays_get_number: Option<i32>,
    /// a loop of 2 reads; named after its count `string_arrays_get_number`
    #[br(if(version > 1), count = string_arrays_get_number.unwrap_or_default() as usize)]
    #[bw(assert(string_arrays.is_some() == ((*version) > 1)))]
    pub string_arrays: Option<Vec<BxsDataEntry6>>,
    /// game: `mVectorArrays.getNumber()`
    /// helper 0x140a91060; read into the temporary `&length`; named by the save's write in the same place (0x1416e4fa0, write at 0x140a913c7)
    #[br(temp, if(version > 1))]
    #[bw(try_calc = array.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    vector_arrays_get_number: Option<i32>,
    /// game: `array`
    /// a loop of 2 reads; named by the save's write in the same place (0x1416e4fa0)
    #[br(if(version > 1), count = vector_arrays_get_number.unwrap_or_default() as usize)]
    #[bw(assert(array.is_some() == ((*version) > 1)))]
    pub array: Option<Vec<BxsDataEntry7>>,
    /// game: `&numberUserHeap`
    /// helper 0x140a91060
    #[br(temp, if(version > 3))]
    #[bw(try_calc = user_heap.as_ref().map(|v| i32::try_from(v.len())).transpose())]
    number_user_heap: Option<i32>,
    /// a loop of 5 reads; named after its count `number_user_heap`
    #[br(if(version > 3), count = number_user_heap.unwrap_or_default() as usize)]
    #[bw(assert(user_heap.is_some() == ((*version) > 3)))]
    pub user_heap: Option<Vec<BxsDataEntry8>>,
    /// game: `&mUnitID`
    /// helper 0x140a91060
    #[br(if(!(version < 3)))]
    #[bw(assert(unit_id.is_some() == (!((*version) < 3))))]
    pub unit_id: Option<i32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct BxsRuntimeEntry1 {
    /// game: `&haveData`
    /// read at 0x14171d3ec
    pub have_data: u8,
    /// unnamed in the binary
    /// read by 0x1416dbab0
    #[br(if(have_data == 1), args(ver))]
    #[bw(assert(bxs_data.is_some() == ((*have_data) == 1)))]
    pub bxs_data: Option<Box<BxsData>>,
}

/// Read by `FUN_14171c470` (`xsruntime.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, build: u32))]
#[bw(import(build: u32))]
pub struct BxsRuntime {
    /// game: `&version`
    /// read at 0x14171c543
    pub version: u32,
    /// game: `&tempID`
    /// read at 0x14171c7ba
    #[br(if(version < 3))]
    #[bw(assert(temp_id.is_some() == ((*version) < 3)))]
    pub temp_id: Option<u32>,
    /// game: `&mPlayerID`
    /// helper 0x140a91060
    pub player_id: i32,
    /// game: `&mName`
    /// helper 0x140932010
    pub name: SigString,
    /// unnamed in the binary
    /// read by 0x14173fde0
    #[br(args(ver))]
    pub bxs_syscall_module: BxsSyscallModule,
    /// unnamed in the binary
    /// read by 0x14172bb40
    #[br(args(ver))]
    pub bxs_source: BxsSource,
    /// game: `&numDatas`
    /// read at 0x14171d0b5
    #[br(temp)]
    #[bw(try_calc = u32::try_from(datas.len()))]
    num_datas: u32,
    /// a loop of 2 reads; named after its count `num_datas`
    #[br(count = num_datas as usize, args { inner: (ver,) })]
    pub datas: Vec<BxsRuntimeEntry1>,
    /// game: `&mInstanceLimit`
    /// helper 0x140a91060
    pub instance_limit: i32,
    /// game: `&mCaseSensitive`
    /// helper 0x140ccd170
    pub case_sensitive: u8,
    /// game: `&mWarningsOn`
    /// helper 0x140ccd170
    pub warnings_on: u8,
    /// game: `&mInfoMessagesOn`
    /// helper 0x140ccd170
    pub info_messages_on: u8,
    /// game: `&mRunMessagesOn`
    /// helper 0x140ccd170
    pub run_messages_on: u8,
    /// game: `&mListInterpreter`
    /// helper 0x140ccd170
    pub list_interpreter: u8,
    /// game: `&mListFunctionEntry`
    /// helper 0x140ccd170
    pub list_function_entry: u8,
    /// game: `&mGenerateListing`
    /// helper 0x140ccd170
    pub generate_listing: u8,
    /// game: `&mDebugTokenizer`
    /// helper 0x140ccd170
    pub debug_tokenizer: u8,
    /// game: `&mDebugCode`
    /// helper 0x140ccd170
    pub debug_code: u8,
    /// aoe2rec: 8 bytes from build 188329 (68.9, but not 68.9 build 185872);
    /// `01 01 01 00 00 00 00 01` in the corpus. Assumed at the end of the runtime: every rec
    /// of that build in the corpus has an XS script, so they could also follow it in `World`.
    #[br(if(build >= BUILD_188329))]
    #[bw(assert(unknown_68_9.is_some() == (build >= BUILD_188329)))]
    pub unknown_68_9: Option<[u8; 8]>,
}
