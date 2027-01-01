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

## app pieces
Shell and `page` (`components/shell.rs`), Load with `problem` and `nothing` (`components/loading.rs`),
screen skeletons (`components/skeletons.rs`), `web_picture` and generated art
(`components/pictures.rs`), and behind the `desktop` feature `desktop::run`, `PictureCache` (disk
cache with a size limit), `data_dir`, `save` and `load`.

`glint-web` (`crates/glint-web`): a hidden web page in its own process, read by the app.

## dashboard pieces
`components/appearance.rs`: `AppearancePanel` (preset, accent, radius, density, shadows, sidebar mode
and side, layout: live for the whole app), `appearance_button`, `WidgetBoard` and `Widget`
(reorder, hide, Grid, Columns or Stack), `Arrangement` (`set_sidebar_mode`, `set_sidebar_side`,
`set_layout`). Theme: `Preset` (light mono, soft gradient, dark), `Density`, `Shadows`, `set_preset`,
`set_radius`, `set_density`, `set_shadows`, `Theme::space`. Sidebar: `SidebarMode` (expanded, rail,
floating, hidden) and `Side`; `Shell` follows them. Tabs: `TabsVariant::Solid` (pill navigation).
Cards: `CardVariant::Inverted` and `Gradient`, `Card::fill`. Stat: `fill`, `chart`, `caption`,
`footer`. Charts: `BarFill` (solid, gradient, hatched, hatched focus), `average_line`, `replay_on`,
`fade_in`, `TickGauge`. Gaps fixed: `List` rows with `ListRow::height`, `Cell::sort_key`,
`DataGrid::select_on_click`, `SearchField::clear_when` and `focus_when`, `Chip::check(false)`,
`desktop::load_checked`, distinct `Theme::series` colours.

## sidebars, shell and motion controls
`components/sidenav.rs`: `SideNav` in six designs (`SideNavStyle`: Expanded, Rail, Dock, Split,
Inset, Drawer), `NavHover` (Fill, Slide, Scale, Glow), `NavIndicator` (Pill, Solid, Bar, Dot),
all radius and collapse animated. `Shell`: `.design(style)`, `.nav(element)` for any menu of your
own, `.preview()` (title bar control forcing Normal, Loading, Empty or Error; screens opt in with
`loading::screen`), `.settings()`, `.transition(PageTransition, ms)` (Fade, Rise, Slide, Drift; the
new screen eases in, the old one is replaced at once). `scroll::set_default_style` restyles every
scrollbar. `Card::hover_effect(CardHover::{Lift, Glow, Border})`.

## Left out on purpose
3D globe and model viewers, 3D tilt and card perspective, text on a curve, warped or morphing text,
webcam and video effects, image distortion, CSS-only utilities, form-state libraries, router links.
Rich text editor, Markdown and code editing are already good in `gpui-kit`; use those.

## Sidebar and shell spacing

- `SideNav::spacing(Spacing { row, gap, pad, icon_gap, wide, narrow, indent, stacked })`; `Spacing::rail()` gives the rail's labelled icons. One fixed icon column keeps icons and labels aligned in every design and state.
- `NavItem::avatar`, `.unread`, `.show_first(n)` (nested rows) and `SideNav::show_first(n)` (top level) add pictures, unread dots and a "Show more" row. `SideNav::on_toggle` adds a visible collapse button.
- `Shell::header(Header { height, pad, gap, search_width })` sets the bar under the title bar that holds the search, status and tools. `shell::set_page_spacing(pad, gap, cx)` sets every page's padding and gap; both follow density.
