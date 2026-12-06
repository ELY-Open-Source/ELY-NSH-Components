import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("AddressForm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AddressForm" } } });
    await app.waitFor("label:Address line 1");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("AddressForm"));
    await app.type("label:Address line 1", "1 Main St");
    await app.type("label:City", "Oslo");
    await app.type("label:Postal code", "0150");
    await app.press("role:button[Ship]");
    await app.waitFor("role:alert[Required]");
    await app.type("label:Country", "Norway");
    await app.keyboard.press("enter");
    await app.waitFor("text:address=1 Main St,,Oslo,,0150,Norway");
  });
});
