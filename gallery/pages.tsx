import { type JSX, signal, Text, View } from "nsh";
import { Button, HStack, TradingHotkeyBar } from "ely/ui";
import { copy, fill } from "./copy";

/** A component page: its catalog number and name, and its demo. */
export interface Page {
  number: string;
  name: string;
  Demo: () => JSX.Element;
}

/** A labeled block of a demo. */
function Section(props: { title: string; children: JSX.Element }) {
  return (
    <View class="gap-2">
      <Text class="font-mono text-xs font-medium uppercase text-muted-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

function ButtonDemo() {
  const pressed = signal(0);
  const press = () => pressed.set(pressed() + 1);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="gap-2 items-start">
          <Button label={copy.button.accent} variant="accent" onPress={press} />
          <Button label={copy.button.primary} variant="primary" onPress={press} />
          <Button label={copy.button.outline} onPress={press} />
          <Button label={copy.button.quiet} variant="quiet" onPress={press} />
        </View>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Button label={copy.button.small} size="small" onPress={press} />
          <Button label={copy.button.default} onPress={press} />
          <Button label={copy.button.large} size="large" onPress={press} />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <Button label={copy.button.disabled} disabled />
          <Text class="font-mono text-xs text-foreground">{fill(copy.button.pressed, { n: pressed() })}</Text>
        </View>
      </Section>
    </View>
  );
}

function HStackDemo() {
  return (
    <Section title={copy.sections.sizes}>
      <View class="gap-4">
        <HStack size="small">
          <Button label={copy.button.small} size="small" />
          <Button label={copy.button.small} size="small" />
        </HStack>
        <HStack>
          <Button label={copy.button.default} />
          <Button label={copy.button.default} />
        </HStack>
        <HStack size="large">
          <Button label={copy.button.large} size="large" />
          <Button label={copy.button.large} size="large" />
        </HStack>
      </View>
    </Section>
  );
}

function HotkeyDemo() {
  const last = signal("");
  const actions = [
    { id: copy.hotkey.buy, label: copy.hotkey.buy, key: "f1", variant: "accent" as const },
    { id: copy.hotkey.sell, label: copy.hotkey.sell, key: "f2", variant: "primary" as const },
    { id: copy.hotkey.cancel, label: copy.hotkey.cancel, key: "f3", variant: "outline" as const },
    { id: copy.hotkey.flatten, label: copy.hotkey.flatten, key: "f4", variant: "quiet" as const },
  ];
  return (
    <View class="gap-4">
      <TradingHotkeyBar actions={actions} onAction={({ id }) => last.set(id)} />
      <Text class="font-mono text-xs text-foreground">{fill(copy.hotkey.last, { action: last() })}</Text>
    </View>
  );
}

/** Every component page, in catalog order. */
export const pages: Page[] = [
  { number: "0001", name: "Button", Demo: ButtonDemo },
  { number: "0099", name: "HStack", Demo: HStackDemo },
  { number: "0395", name: "TradingHotkeyBar", Demo: HotkeyDemo },
];
