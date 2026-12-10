import { View } from "nsh";
import { EmailTemplateEditor } from "ely/saas";
import { sample } from "../samples/saas";

/** 1135 EmailTemplateEditor: the emails a workspace sends: a template picked from a menu, its subject and body edited, the placeholders it can use each with a copy key, and keys to send a test or save. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmailTemplateEditor templates={sample.email_templates} subjects={sample.email_subjects} bodies={sample.email_bodies} placeholders={sample.email_placeholders} />
      <EmailTemplateEditor templates={sample.email_templates} subjects={sample.email_subjects} bodies={sample.email_bodies} placeholders={sample.email_placeholders} variant="floating" />
    </View>
  );
}
