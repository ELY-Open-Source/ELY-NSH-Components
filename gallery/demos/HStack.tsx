import { View } from "nsh";
import { Button, HStack } from "ely/ui";
import { copy } from "../copy";
import { Section } from "../section";

/** 0099 HStack: its three gaps. */
export function Demo() {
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
