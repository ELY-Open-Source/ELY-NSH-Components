import { signal, Text, View } from "nsh";
import { HStack, Rating } from "ely/ui";
import { copy, fill } from "../copy";
import { Section } from "../section";

/** 0054 Rating: pads light one after another up to the chosen step; the bars look rises like a signal meter. */
export function Demo() {
  const level = signal(3);
  return (
    <View class="gap-6">
      <Section title={copy.sections.variants}>
        <HStack>
          <View class="gap-2">
            <Rating label={copy.rating.label} value={3} step={copy.rating.star} onChange={({ value }) => level.set(value)} />
            <Text class="font-mono text-xs text-foreground">{fill(copy.rating.value, { n: level(), total: 5 })}</Text>
          </View>
          <Rating label={copy.rating.label} value={4} step={copy.rating.star} variant="bars" />
        </HStack>
      </Section>
      <Section title={copy.sections.sizes}>
        <HStack>
          <Rating label={copy.rating.label} value={2} step={copy.rating.star} size="small" />
          <Rating label={copy.rating.label} value={2} step={copy.rating.star} size="large" />
        </HStack>
      </Section>
      <Section title={copy.sections.states}>
        <Rating label={copy.rating.label} value={3} step={copy.rating.star} disabled />
      </Section>
    </View>
  );
}
