import { View } from "nsh";
import { SettingsLayout } from "ely/saas";
import { sample } from "../samples/saas";

/** 1121 SettingsLayout: the frame around every settings page: a sidebar of pages grouped by area, the open page's title and area over its pane, and a filter that narrows the pages. */
export function Demo() {
  return (
    <View class="gap-6">
      <SettingsLayout sections={sample.settings_areas} items={sample.settings_pages} members={sample.settings_members} hints={sample.settings_hints} footer={sample.settings_footer} />
      <SettingsLayout sections={sample.settings_areas} items={sample.settings_pages} members={sample.settings_members} hints={sample.settings_hints} footer={sample.settings_footer} variant="ink" />
    </View>
  );
}
