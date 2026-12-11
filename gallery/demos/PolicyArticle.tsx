import { View } from "nsh";
import { PolicyArticle } from "ely/gov";
import { sample } from "../samples/gov";

/** 2426 PolicyArticle: a policy document: its title and number, who issued it and when, its contents to jump through, and the section in view. */
export function Demo() {
  return (
    <View class="gap-6">
      <PolicyArticle title={sample.policy_title} number="No. 14" facts={sample.policy_facts} headings={sample.policy_headings} sections={sample.policy_sections} />
      <PolicyArticle title={sample.policy_title} number="No. 14" facts={sample.policy_facts} headings={sample.policy_headings} sections={sample.policy_sections} variant="numbered" />
    </View>
  );
}
