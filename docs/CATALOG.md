# Catalog

One entry per idea, merged across shadcn/ui, Ant Design, Mantine, HeroUI, Magic UI, Aceternity UI,
React Bits (lists fetched from their sites) and BoardLocal. Radix and React Aria publish no list on their
index pages; their primitives are covered by the entries below.

## actions (`components/actions.rs`)
Button (variants, sizes, loading), IconButton, ButtonGroup, SplitButton, ToggleButton, ToggleGroup,
FloatingActionButton (speed dial), CopyButton, RippleButton, ShimmerButton, GlowButton, HoldToConfirmButton,
SlideToConfirm, StatefulButton (idle, loading, done), Link

## controls (`components/controls.rs`)
Switch (BoardLocal), IconSwitch (theme toggle), Checkbox (spring tick), CheckboxGroup, RadioGroup,
RadioCards, SegmentedControl (BoardLocal gliding tabs), Slider, RangeSlider, ElasticSlider, AngleDial,
Rating, EmojiRating, Stepper number (plus/minus), Chip (selectable)

## inputs (`components/inputs.rs`)
TextField (floating label, error shake), Textarea, PasswordField (strength bar), SearchField,
NumberField, PinInput, TagsInput, MaskedInput, InputGroup, VanishingPlaceholderInput, Field, Fieldset,
Form layout, FileDropzone, FileList with progress, SignaturePad, ColorPicker, ColorSwatches

## pickers (`components/pickers.rs`)
Select (BoardLocal dropdown), MultiSelect, Combobox / Autocomplete, ListBox, Cascader, TreeSelect,
Transfer, Mentions, IconPicker (BoardLocal), EmojiPicker

## overlays (`components/overlays.rs`)
Dialog, AlertDialog, Drawer (4 sides), BottomSheet (drag to close), Popover, Tooltip, HoverCard,
DropdownMenu (submenus, shortcuts), ContextMenu, CommandPalette (BoardLocal), ToastStack,
NotificationBanner, Popconfirm, Tour, Lightbox

## navigation (`components/navigation.rs`)
Tabs (sliding underline and pill), Breadcrumbs, Pagination, Steps, Sidebar (collapsible), Navbar,
FloatingDock (magnify), Menubar, TableOfContents, BottomNav (mobile), Burger (animated icon), BackToTop

## layout (`components/layout.rs`)
Card, Panel, Stack, Grid, BentoGrid, Masonry, Divider, AspectRatio, ScrollArea, Splitter,
Resizable, Accordion, Collapsible, Spoiler (show more), ScrollShadow, DeviceFrame (phone, browser)

## data (`components/data.rs`)
Table (sort, select, sticky head), DataTable (filter, page), VirtualList, Tree, FileTree, Timeline,
Descriptions, Stat, Badge, Indicator, Tag, Avatar, AvatarGroup, Kbd, CodeBlock, JsonViewer,
DiffView, KanbanBoard (drag), SortableList, SwipeRow

## feedback (`components/feedback.rs`)
Alert, Callout, Progress (bar, indeterminate, striped), RingProgress, SemiCircleProgress, Meter,
Spinner set (ring, dots, bars, pulse, orbit), Skeleton (shimmer), LoadingOverlay, EmptyState, Result,
MultiStepLoader, StatusDot, LiquidGauge

## datetime (`components/datetime.rs`)
Calendar, DatePicker, DateRangePicker, MonthPicker, YearPicker, TimePicker (wheel), DateTimeField,
MiniCalendar (week strip), ActivityHeatmap, AgendaList, Countdown, Clock

## charts (`components/charts.rs`)
LineChart, AreaChart, BarChart, StackedBar, BarsList, DonutChart, PieChart, RadarChart,
RadialBar, Gauge, Sparkline, ScatterChart, CandlestickChart, FunnelChart, Treemap

## text (`components/text_fx.rs`)
Typewriter, TextGenerate (word by word), FlipWords, NumberTicker, RollingDigits, SplitText,
GradientText, ShinyText, GlitchText, DecryptedText, WaveText, MarkerHighlight, SparklesText,
SplitFlap

## motion (`components/motion_fx.rs`)
FadeIn, Stagger, Presence, Marquee, AnimatedList, BorderBeam, ShineBorder, SpotlightCard,
GlowCard (follow pointer), LiftCard, FlipCard, CardStack, ExpandableCard, Carousel,
CompareSlider, Confetti, Particles, Meteors, OrbitingIcons, AnimatedBeam, Magnetic, Lens

## backgrounds (`fx/`)
Shader engine (CPU) with: Aurora, Plasma, Waves, Silk, Iridescence, MetaBalls, Vortex, Starfield,
Noise/Grain, Dither, GridGlow, DotField, Ripple, LightRays, Topography, LiquidGlass (from BoardLocal)

## ai (`components/ai.rs`)
ChatBubble, MessageList, PromptInput, SuggestionChips, ThinkingIndicator, StreamingText,
ReasoningPanel, ToolCallCard, PlanSteps, SourcesList, InlineCitation, ModelSelector,
Terminal, TestResults, VoicePill (BoardLocal)

## workbench (`components/workbench.rs`)
Label, Picture (loading and fallback), Attachment (upload states), Marker, Autocomplete, Toolbar,
StatusBar, Settings, Questionnaire, CodeEditor (the kit's editor; no language colours without its
tree-sitter features), DockLayout (the kit's dock: tabs, splits, resizing, zoom)

`MenuItem` also has `.link(url)` and `.content(..)` rows, and long menus scroll.

## newer pieces
TitleBar (and `window_border` for Linux), DataGrid (`components/datatable.rs`: virtualised, lazy rows,
resize, reorder, frozen columns, keyboard), List (`components/list.rs`: virtualised, search, sections),
SankeyDiagram, Markdown (`components/text.rs`), SplitPanes, dashboard grid, TimeField,
History (`components/history.rs`: undo and redo)

## Left out on purpose
3D globe and model viewers, 3D tilt and card perspective, text on a curve, warped or morphing text,
webcam and video effects, image distortion, CSS-only utilities, form-state libraries, router links.
Rich text editor, Markdown and code editing are already good in `gpui-kit`; use those.
