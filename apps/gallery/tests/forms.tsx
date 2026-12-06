import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  AddressForm, ConsentForm, DynamicFieldList, FieldSet, FilterBar, FilterPanel, Form, FormField, FormSection, FormWizard,
  KeyValueEditor, LoginForm, PaymentCardForm, QueryBuilder, SearchBar, SignaturePad, SignupForm, SortMenu, SurveyQuestion,
  TextField, ValidationSummary,
} from "ely-nsh";

// Test-only probes: each control writes what it holds as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const log = (name: string, first = "") => {
    const v = signal(first);
    return { v, read: () => `${name}=${v()}` };
  };
  const form = log("form"), login = log("login"), signup = log("signup"), card = log("card"), address = log("address");
  const step = signal(1), wizard = log("wizard"), summary = log("summary"), search = log("search"), query = signal("");
  const filter = signal<string[]>([]), panel = signal<string[]>([]), sort = signal("Newest");
  const rows = signal<string[]>([]), pairs = signal<string[]>([]), cond = signal<string[]>([]), mode = signal("all");
  const sig = log("sig", "0"), survey = signal<string[]>([]), many = signal<string[]>([]), consent = log("consent");
  const join = (v: string[]) => v.join(",");
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["Form", () => (
          <Form title="Probe form" submit="Go" onSubmit={() => form.v.set("sent")}>
            <TextField label="Probe name" />
          </Form>
        )],
        ["LoginForm", () => <LoginForm onSubmit={({ value }) => login.v.set(join(value))} onForgot={() => login.v.set("forgot")} />],
        ["SignupForm", () => <SignupForm onSubmit={({ value }) => signup.v.set(join(value))} />],
        ["PaymentCardForm", () => <PaymentCardForm onSubmit={({ value }) => card.v.set(join(value))} />],
        ["AddressForm", () => <AddressForm submit="Ship" onSubmit={({ value }) => address.v.set(join(value))} />],
        ["FormField", () => (
          <FormField label="Probe field" required error="Probe error">
            <TextField label="Probe input" />
          </FormField>
        )],
        ["FieldSet", () => <FieldSet legend="Probe set"><TextField label="Probe A" /></FieldSet>],
        ["FormSection", () => <FormSection legend="Probe section"><TextField label="Probe B" /></FormSection>],
        ["FormWizard", () => (
          <FormWizard
            steps={["One", "Two", "Three"]}
            current={step()}
            onNext={() => step.set(step() + 1)}
            onBack={() => step.set(step() - 1)}
            onSelect={({ step: s }) => step.set(s)}
            onFinish={() => wizard.v.set("done")}
          />
        )],
        ["ValidationSummary", () => <ValidationSummary errors={["Probe missing", "Probe missing"]} onSelect={({ index }) => summary.v.set(String(index))} />],
        ["SearchBar", () => <SearchBar label="Probe search" value={query()} onChange={({ value }) => query.set(value)} onSubmit={({ value }) => search.v.set(value)} />],
        ["FilterBar", () => <FilterBar label="Probe filters" options={["A", "B"]} value={filter()} onChange={({ value }) => filter.set(value)} />],
        ["FilterPanel", () => (
          <FilterPanel label="Probe panel" groups={["G1", "G2"]} sizes={[2, 1]} options={["A", "B", "C"]} value={panel()} onApply={({ value }) => panel.set(value)} />
        )],
        ["SortMenu", () => <SortMenu options={["Newest", "Oldest"]} value={sort()} onChange={({ value }) => sort.set(value)} />],
        ["QueryBuilder", () => (
          <QueryBuilder label="Probe query" fields={["Track", "Tempo"]} value={cond()} mode={mode() as "all" | "any"} onChange={({ value }) => cond.set(value)} onMode={({ mode: m }) => mode.set(m)} />
        )],
        ["DynamicFieldList", () => <DynamicFieldList label="Probe list" value={rows()} onChange={({ value }) => rows.set(value)} />],
        ["KeyValueEditor", () => <KeyValueEditor label="Probe pairs" value={pairs()} onChange={({ value }) => pairs.set(value)} />],
        ["SignaturePad", () => <SignaturePad label="Probe pad" onChange={({ value }) => sig.v.set(String(value.length))} />],
        ["SurveyQuestion", () => <SurveyQuestion question="Probe question" options={["Low", "High"]} value={survey()} onChange={({ value }) => survey.set(value)} />],
        ["SurveyMultiple", () => <SurveyQuestion question="Probe many" variant="multiple" options={["X", "Y"]} value={many()} onChange={({ value }) => many.set(value)} />],
        ["ConsentForm", () => <ConsentForm text="Probe terms" label="Probe agree" onAccept={() => consent.v.set("accept")} onDecline={() => consent.v.set("decline")} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[form, login, signup, card, address, wizard, summary, search, sig, consent].map((p) => <Text>{p.read()}</Text>)}
      <Text>{`step=${step()}`}</Text>
      <Text>{`filter=${join(filter())}`}</Text>
      <Text>{`panel=${join(panel())}`}</Text>
      <Text>{`sort=${sort()}`}</Text>
      <Text>{`rows=${join(rows())}|${rows().length}`}</Text>
      <Text>{`pairs=${join(pairs())}|${pairs().length}`}</Text>
      <Text>{`cond=${join(cond())}|${mode()}`}</Text>
      <Text>{`survey=${join(survey())}`}</Text>
      <Text>{`many=${join(many())}`}</Text>
    </View>
  );
}

mount(Fixture);
