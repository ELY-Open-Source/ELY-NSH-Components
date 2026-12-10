import { View } from "nsh";
import { LinkPreviewCard } from "ely/social";
import { sample } from "../samples/social";

/** 1866 LinkPreviewCard: a link pasted into a post: the page's picture, its site, title and summary folded to two lines, and the address as an outside link. */
export function Demo() {
  return (
    <View class="gap-6">
      <LinkPreviewCard url={sample.link_url} site={sample.link_site} title={sample.link_title} summary={sample.link_summary} src={sample.photo} />
      <LinkPreviewCard url={sample.link_url} site={sample.link_site} title={sample.link_title} summary={sample.link_summary} src="" variant="bleed" />
    </View>
  );
}
