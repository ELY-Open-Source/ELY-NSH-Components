import { colorScheme, computed, effect, List, mount, Scroll, signal, Storage, Text, untracked, View, windowSize, type JSX, type ListRef } from "nsh";
import { Button, Themes } from "ely/ui";
import { copy, fill } from "./gallery/copy";
import { pages } from "./gallery/pages";

const themes = Themes.list();
// Below this width the component list sits above the page.
const WIDE = 768;
// Storage keys of the page, the theme and the Omarchy hook setting, restored at launch.
const PAGE = "page";
const THEME = "theme";
const HOOK = "hook";
// Theme 11: follows the Omarchy theme, offered only on Omarchy.
const OMARCHY = "omarchy";

/** The theme switcher: one button per theme, the current one filled; on Omarchy also theme 11 and the hook toggle. */
function ThemeSwitcher() {
  const current = signal(themes[0].id);
  const omarchy = signal(Themes.follow(false));
  const hooked = signal(false);
  const choose = async (id: string) => {
    if (id === OMARCHY) Themes.follow(true);
    else {
      Themes.follow(false);
      await Themes.set(id);
    }
    current.set(id);
    await Storage.setItem(THEME, id);
  };
  const hook = async (on: boolean) => {
    Themes.hook(on);
    hooked.set(on);
    await Storage.setItem(HOOK, on ? "on" : "off");
  };
  Storage.getItem(HOOK).then((on) => hooked.set(on === "on"));
  Storage.getItem(THEME).then((id) => {
    if (id !== null && (themes.some((theme) => theme.id === id) || (omarchy() && id === OMARCHY))) return choose(id);
    if (omarchy()) return choose(OMARCHY);
  });
  const ids = computed(() => [...themes.map((theme) => ({ id: theme.id, name: theme.name })), ...(omarchy() ? [{ id: OMARCHY, name: copy.omarchy.theme }] : [])]);
  return (
    <View class="gap-2">
      <View class="flex-row items-center gap-2">
        <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{copy.theme}</Text>
        <Scroll horizontal class="flex-1">
          <View testID="themes" class="flex-row gap-2">
            {ids().map((theme) => (
              <Button
                label={theme.name}
                size="small"
                variant={current() === theme.id ? "primary" : "outline"}
                onPress={() => choose(theme.id)}
              />
            ))}
          </View>
        </Scroll>
      </View>
      {omarchy() ? (
        <View class="flex-row">
          <Button label={hooked() ? copy.omarchy.hookOn : copy.omarchy.hookOff} size="small" variant="outline" onPress={() => hook(!hooked())} />
        </View>
      ) : null}
    </View>
  );
}

function App() {
  const selected = signal(0);
  const demo = signal<{ Demo: () => JSX.Element } | null>(null);
  const open = (i: number) => {
    selected.set(i);
    demo.set(null);
    pages[i].load().then((loaded) => {
      if (selected() === i) demo.set(loaded);
    });
  };
  const show = (i: number) => {
    open(i);
    return Storage.setItem(PAGE, pages[i].number);
  };
  const restored = signal<number | null>(null);
  Storage.getItem(PAGE).then((number) => {
    const i = Math.max(0, pages.findIndex((page) => page.number === number));
    open(i);
    restored.set(i);
  });
  effect(() => console.log(`appearance ${colorScheme()} at ${Date.now()}`));
  const wide = computed(() => windowSize().width >= WIDE);
  let entries: ListRef | undefined;
  // The list turns from a row to a column at WIDE, which scrolls it back to its start: keep the page's row in view.
  effect(() => {
    wide();
    entries?.scrollToIndex({ index: untracked(selected), animated: false });
  });
  // Built once the stored page is read, so it opens at that row before its first frame.
  const list = () => {
    const start = restored();
    return start === null ? null : (
      <List
        ref={(node) => (entries = node)}
        each={pages}
        keyExtractor={(page) => page.number}
        initialScrollIndex={start}
        horizontal={!wide()}
        class={wide() ? "flex-1" : "h-8"}
        contentClass="gap-2"
      >
        {(page, i) => (
          <Button
            label={`${page().number} ${page().name}`}
            size="small"
            variant={selected() === i() ? "primary" : "outline"}
            onPress={() => show(i())}
          />
        )}
      </List>
    );
  };
  return (
    <View testID="gallery" class="flex-1 bg-background pt-[env(safe-area-inset-top)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)]">
      <View class="gap-3 border-b-2 border-border p-4">
        <Text class="font-mono text-lg font-medium uppercase text-foreground">{copy.title}</Text>
        <ThemeSwitcher />
      </View>
      <View class={wide() ? "flex-1 flex-row" : "flex-1"}>
        <View class={wide() ? "w-64 gap-2 border-r-2 border-border p-4" : "gap-2 border-b-2 border-border p-4"}>
          <View class="flex-row justify-between">
            <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{copy.components}</Text>
            <Text class="font-mono text-xs text-muted-foreground">{fill(copy.count, { n: pages.length })}</Text>
          </View>
          {list()}
        </View>
        <Scroll class="flex-1">
          <View class="gap-4 p-6">
            <Text class="font-mono text-lg font-medium uppercase text-foreground">
              {pages[selected()].number} {pages[selected()].name}
            </Text>
            {(() => {
              const loaded = demo();
              return loaded ? <loaded.Demo /> : null;
            })()}
          </View>
        </Scroll>
      </View>
    </View>
  );
}

mount(App);
