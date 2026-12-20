use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum CompileErrorKind {
  ArgAttributeMinExceedsMax {
    min: u64,
    max: u64,
  },
  ArgAttributeRequiresMultipleOrVariadic {
    key: Name,
  },
  ArgAttributeRequiresOption {
    key: Name,
  },
  ArgumentCountParse {
    key: Name,
    value: String,
    source: ParseIntError,
  },
  ArgumentCountValue {
    key: Name,
    value: String,
  },
  ArgumentPatternRegex {
    source: regex::Error,
  },
  AttributeArgumentCountMismatch {
    attribute: Name,
    found: usize,
    min: usize,
    max: usize,
  },
  AttributeArgumentExpression {
    attribute: Name,
  },
  AttributeKeyMissingValue {
    key: Name,
  },
  AttributeKeyTakesNoValue {
    key: Name,
  },
  AttributePositionalFollowsKeyword,
  BacktickShebang,
  CircularRecipeDependency {
    recipe: String,
    circle: Vec<String>,
  },
  CircularVariableDependency {
    variable: String,
    circle: Vec<String>,
  },
  ConstEval(ConstEvalError),
  DependencyArgumentCountMismatch {
    dependency: Namepath,
    found: usize,
    min: usize,
    max: usize,
  },
  DuplicateArgAttribute {
    arg: String,
    first: usize,
  },
  DuplicateAttribute {
    attribute: Name,
    first: usize,
  },
  DuplicateAttributeKey {
    attribute: String,
    key: String,
  },
  DuplicateDefault {
    recipe: String,
  },
  DuplicateFunctionParameter {
    function: String,
    parameter: String,
  },
  DuplicateGroupAttribute {
    first: usize,
    group: StringLiteral,
  },
  DuplicateOption {
    recipe: String,
    option: Switch,
  },
  DuplicateParameter {
    recipe: String,
    parameter: String,
  },
  DuplicateSet {
    setting: String,
    first: usize,
  },
  DuplicateUnexport {
    variable: String,
  },
  DuplicateVariable {
    variable: String,
  },
  EscapeEndOfFile,
  ExitMessageAndNoExitMessageAttribute {
    recipe: String,
  },
  ExpectedKeyword {
    expected: Vec<Keyword>,
    found: Token,
  },
  ExportUnexported {
    variable: String,
  },
  ExtraLeadingWhitespace,
  ExtraneousAttributes {
    count: usize,
  },
  FlagAndPatternArgAttribute {
    parameter: String,
  },
  FlagAndValueArgAttribute {
    parameter: String,
  },
  FlagAttributeTakesNoValue {
    parameter: String,
  },
  FlagWithDefault {
    parameter: String,
  },
  FunctionArgumentCountMismatch {
    arguments: usize,
    expected: RangeInclusive<usize>,
    function: String,
  },
  GlobParse {
    source: glob::ParseError,
  },
  GlobShellExpanded,
  GuardAndInfallibleSigil,
  IncompatibleSettings {
    first: Keyword,
    first_line: usize,
    second: Keyword,
  },
  InconsistentLeadingWhitespace {
    expected: String,
    found: String,
  },
  Internal {
    message: String,
  },
  InvalidAttribute {
    item_kind: ItemKind,
    item_name: String,
    attribute: Box<Attribute>,
  },
  InvalidDryRun {
    value: String,
  },
  InvalidEscapeSequence {
    character: char,
  },
  InvalidIndentation {
    message: &'static str,
  },
  InvalidMinimumVersion {
    source: &'static str,
    version: String,
  },
  InvalidShellRecipeAttribute {
    attribute: Box<Attribute>,
    recipe: String,
  },
  InvalidSignal {
    signal: String,
  },
  ListFeature(ListFeature),
  MappedDependencyMultipleStarredArguments,
  MappedDependencyWithoutListsSetting,
  MappedDependencyWithoutStarredArgument,
  MinimumVersion {
    current: Version,
    minimum: Version,
  },
  MismatchedClosingDelimiter {
    close: Delimiter,
    open: Delimiter,
    open_line: usize,
  },
  MissingAttributeKey {
    attribute: Name,
    key: &'static str,
  },
  MixedLeadingWhitespace {
    whitespace: String,
  },
  NoCdAndWorkingDirectoryAttribute {
    recipe: String,
  },
  OptionNameContainsEqualSign {
    parameter: String,
  },
  OptionNameEmpty {
    parameter: String,
  },
  OptionNameStartsWithDash {
    parameter: String,
  },
  ParameterFollowsVariadicParameter {
    parameter: String,
  },
  ParsingRecursionDepthExceeded,
  Redefinition {
    first: usize,
    first_type: ItemKind,
    name: String,
    second_type: ItemKind,
  },
  RequiredParameterFollowsDefaultParameter {
    parameter: String,
  },
  ScriptAndShellAttribute {
    recipe: String,
  },
  SettingExpression {
    setting: Keyword,
  },
  ShellExpansion {
    err: shellexpand::LookupError<env::VarError>,
  },
  ShortOptionWithMultipleCharacters {
    parameter: String,
  },
  StarredArgumentOutsideMappedDependency,
  UndefinedArgAttribute {
    argument: String,
  },
  UndefinedFunction {
    function: String,
  },
  UndefinedVariable {
    variable: String,
  },
  UnexpectedCharacter {
    expected: Vec<char>,
  },
  UnexpectedClosingDelimiter {
    close: Delimiter,
  },
  UnexpectedEndOfToken {
    expected: Vec<char>,
  },
  UnexpectedToken {
    expected: Vec<TokenKind>,
    found: TokenKind,
  },
  UnicodeEscapeCharacter {
    character: char,
  },
  UnicodeEscapeDelimiter {
    character: char,
  },
  UnicodeEscapeEmpty,
  UnicodeEscapeLength {
    hex: String,
  },
  UnicodeEscapeRange {
    hex: String,
  },
  UnicodeEscapeUnterminated,
  UnknownAliasTarget {
    alias: String,
    target: Namepath,
  },
  UnknownAttribute {
    attribute: String,
  },
  UnknownAttributeKey {
    attribute: String,
    key: String,
  },
  UnknownDependency {
    recipe: String,
    unknown: Namepath,
  },
  UnknownSetting {
    setting: String,
  },
  UnknownStartOfToken {
    start: char,
  },
  UnpairedCarriageReturn,
  UnterminatedBacktick,
  UnterminatedInterpolation,
  UnterminatedString,
}
