import { host, type JSX, mount, signal, Text, View } from "nsh";
import { MenuItem } from "nsh/base";
import {
  Button, ButtonGroup, CloseButton, CopyButton, FloatingActionButton, HoldButton, IconButton, KeyCap, LinkButton,
  LoadingButton, SplitButton, ToggleButton,
} from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const n = (name: string) => {
    const count = signal(0);
    return { read: () => `${name}=${count()}`, bump: () => count.set(count() + 1) };
  };
  const button = n("button"), icon = n("icon"), split = n("split"), link = n("link"), fab = n("fab");
  const hold = n("hold"), loading = n("loading"), key = n("key"), close = n("close");
  const toggle = signal(false);
  const range = signal("Week");
  const format = signal("PNG");
  const copied = signal("");
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["Button", () => [<Button label="Save" onPress={button.bump} />, <Button label="Details" disabled onPress={button.bump} />]],
        ["IconButton", () => [<IconButton glyph="plus" label="Add" onPress={icon.bump} />, <IconButton glyph="play" onPress={icon.bump} />]],
        ["ToggleButton", () => <ToggleButton label="Loop" pressed={toggle()} onChange={({ pressed }) => toggle.set(pressed)} />],
        ["ButtonGroup", () => (
          <ButtonGroup label="Range">
            {["Day", "Week", "Month"].map((name) => (
              <ToggleButton label={name} pressed={range() === name} onChange={() => range.set(name)} />
            ))}
          </ButtonGroup>
        )],
        ["SplitButton", () => (
          <SplitButton label="Export" onPress={split.bump}>
            {["PNG", "SVG"].map((name) => (
              <MenuItem onSelect={() => format.set(name)}>
                <Text>{name}</Text>
              </MenuItem>
            ))}
          </SplitButton>
        )],
        ["LinkButton", () => <LinkButton label="Changelog" onPress={link.bump} />],
        ["FloatingActionButton", () => <FloatingActionButton glyph="plus" label="New track" onPress={fab.bump} />],
        ["CopyButton", () => <CopyButton value="#1F6FEB" label="Copy color" onCopy={({ value }) => copied.set(value)} />],
        ["HoldButton", () => <HoldButton label="Erase" onConfirm={hold.bump} />],
        ["LoadingButton", () => <LoadingButton label="Upload" busy onPress={loading.bump} />],
        ["KeyCap", () => <KeyCap label="Esc" onPress={key.bump} />],
        ["CloseButton", () => <CloseButton onPress={close.bump} />],
      ]
        .filter(([name]) => only === null || only === name)
        .map(([, make]) => (make as () => JSX.Element)())}
      <Text>{button.read()}</Text>
      <Text>{icon.read()}</Text>
      <Text>{`toggle=${toggle()}`}</Text>
      <Text>{`range=${range()}`}</Text>
      <Text>{split.read()}</Text>
      <Text>{`format=${format()}`}</Text>
      <Text>{link.read()}</Text>
      <Text>{fab.read()}</Text>
      <Text>{`copied=${copied()}`}</Text>
      <Text>{hold.read()}</Text>
      <Text>{loading.read()}</Text>
      <Text>{key.read()}</Text>
      <Text>{close.read()}</Text>
    </View>
  );
}

mount(Fixture);
