import { signal, Text, View } from "nsh";
import { Button } from "ely/ui";
import { PositionCloseDialog } from "ely/finance";
import { copy, fill } from "../copy";
import { Section } from "../section";

/** 0392 PositionCloseDialog: set the share on the fader, then confirm or cancel. */
export function Demo() {
  const open = signal(false);
  const last = signal("");
  return (
    <View class="gap-6">
      <Section title={copy.sections.states}>
        <View class="gap-2 items-start">
          <Button label={copy.close.open} variant="primary" onPress={() => open.set(true)} />
          <Text class="font-mono text-xs text-foreground">{fill(copy.dialog.last, { action: last() })}</Text>
        </View>
      </Section>
      <PositionCloseDialog
        open={open()}
        symbol="NVDA"
        qty={240}
        onClose={() => {
          last.set(copy.dialog.kept);
          open.set(false);
        }}
        onConfirm={({ qty }) => {
          last.set(String(qty));
          open.set(false);
        }}
      />
    </View>
  );
}
