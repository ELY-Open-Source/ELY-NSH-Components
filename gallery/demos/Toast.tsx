import { signal, View } from "nsh";
import { Button, Toast } from "ely/ui";
import { copy } from "../copy";
import { Section } from "../section";

/** 0082 Toast: save raises a notice at the bottom right; its rule drains, then it fades out. */
export function Demo() {
  const open = signal(false);
  const outline = signal(false);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <View class="flex-row gap-3">
          <Button label={copy.toast.trigger} variant="primary" onPress={() => open.set(true)} />
          <Button label={copy.toast.trigger} variant="outline" onPress={() => outline.set(true)} />
        </View>
      </Section>
      <Toast open={open()} title={copy.toast.title} body={copy.toast.body} action={copy.toast.action} dismiss={copy.toast.dismiss} onClose={() => open.set(false)} />
      <Toast open={outline()} title={copy.toast.title} body={copy.toast.body} dismiss={copy.toast.dismiss} variant="outline" onClose={() => outline.set(false)} />
    </View>
  );
}
