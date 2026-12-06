import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  AutoGrowInput, EmailField, InlineEdit, InputAffix, MaskedInput, OtpInput, PasswordField, PhoneField, PinInput, SearchField,
  TagInput, TextArea, TextField, UrlField,
} from "ely-nsh";

// Test-only probes: each field writes what it holds as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const s = (name: string, start = "") => {
    const v = signal(start);
    return { v, read: () => `${name}=${v()}`, set: ({ value }: { value: string }) => v.set(value) };
  };
  const fixed = s("fixed");
  const name = s("name"), submitted = s("submitted"), notes = s("notes"), password = s("password"), search = s("search");
  const email = s("email"), phone = s("phone"), site = s("site"), code = s("code"), done = s("done"), pin = s("pin");
  const date = s("date"), dated = s("dated"), tempo = s("tempo"), title = s("title", "Take 1"), comment = s("comment");
  const tags = signal<string[]>(["kick"]);
  return (
    <View class="flex-1 gap-2 p-6">
      {[
        ["TextField", () => <TextField label="Name" value={name.v()} onChange={name.set} onSubmit={submitted.set} />],
        ["TextArea", () => <TextArea label="Notes" maxLength={20} value={notes.v()} onChange={notes.set} />],
        ["PasswordField", () => <PasswordField label="Password" value={password.v()} onChange={password.set} />],
        ["SearchField", () => <SearchField label="Search" value={search.v()} onChange={search.set} />],
        ["EmailField", () => <EmailField label="Email" value={email.v()} onChange={email.set} />],
        ["PhoneField", () => <PhoneField label="Phone" value={phone.v()} onChange={phone.set} />],
        ["UrlField", () => <UrlField label="Site" value={site.v()} onChange={site.set} />],
        ["OtpInput", () => <OtpInput label="Code" length={6} value={code.v()} onChange={code.set} onComplete={done.set} />],
        ["PinInput", () => <PinInput label="PIN" length={4} value={pin.v()} onChange={pin.set} onComplete={done.set} />],
        ["MaskedInput", () => (
          <View>
            <MaskedInput label="Date" pattern="####-##-##" value={date.v()} onChange={date.set} onComplete={dated.set} />
            <MaskedInput label="Fixed" pattern="##1#" value={fixed.v()} onChange={fixed.set} />
          </View>
        )],
        ["InputAffix", () => <InputAffix label="Tempo" suffix="BPM" value={tempo.v()} onChange={tempo.set} />],
        ["InlineEdit", () => <InlineEdit label="Title" value={title.v()} onChange={title.set} />],
        ["TagInput", () => <TagInput label="Tags" value={tags()} onChange={({ value }) => tags.set(value)} />],
        ["AutoGrowInput", () => <AutoGrowInput label="Comment" value={comment.v()} onChange={comment.set} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[name, submitted, notes, password, search, email, phone, site, code, done, pin, date, dated, fixed, tempo, title, comment].map((p) => (
        <Text>{p.read()}</Text>
      ))}
      <Text>{`tags=${tags().join(",")}`}</Text>
    </View>
  );
}

mount(Fixture);
