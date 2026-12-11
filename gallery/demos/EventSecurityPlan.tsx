import { View } from "nsh";
import { EventSecurityPlan } from "ely/gov";
import { sample } from "../samples/gov";

/** 2497 EventSecurityPlan: an event's security plan: the event facts, the posts and how many officers each needs, and the pre-event checks with how many are done. */
export function Demo() {
  return (
    <View class="gap-6">
      <EventSecurityPlan event={sample.security_event} facts={sample.event_facts} posts={sample.security_posts} checks={sample.security_checks} done={["Barriers set"]} />
      <EventSecurityPlan event={sample.security_event} facts={sample.event_facts} posts={sample.security_posts} checks={sample.security_checks} done={["Barriers set"]} variant="card" />
    </View>
  );
}
