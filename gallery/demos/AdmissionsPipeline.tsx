import { View } from "nsh";
import { AdmissionsPipeline } from "ely/education";
import { sample } from "../samples/education";

/** 1009 AdmissionsPipeline: applicants on their way in: how many reached each stage as a funnel, a filter by stage, and the applicants at that stage with their programme and date. */
export function Demo() {
  return (
    <View class="gap-6">
      <AdmissionsPipeline stages={sample.adm_stages} names={sample.adm_names} details={sample.adm_details} at={sample.adm_at} />
      <AdmissionsPipeline stages={sample.adm_stages} names={sample.adm_names} details={sample.adm_details} at={sample.adm_at} variant="steps" />
    </View>
  );
}
