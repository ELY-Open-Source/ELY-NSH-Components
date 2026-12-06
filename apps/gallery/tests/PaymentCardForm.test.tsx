import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("PaymentCardForm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PaymentCardForm" } } });
    await app.waitFor("role:button[Save card]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("PaymentCardForm"));
    await app.type("label:Card number", "4242 4242 4242 4241");
    await app.type("label:Name on card", "Ada L");
    await app.type("label:Expiry", "13/29");
    await app.type("label:CVC", "123");
    await app.press("role:button[Save card]");
    await app.waitFor("role:alert[Card number is not valid]");
    await app.waitFor("role:alert[Expiry date is not valid]");
    await app.clear("label:Card number");
    await app.type("label:Card number", "4242 4242 4242 4242");
    await app.clear("label:Expiry");
    await app.type("label:Expiry", "09/29");
    await app.press("role:button[Save card]");
    await app.waitFor("text:card=4242 4242 4242 4242,Ada L,09/29,123");
  });

  test("the card fields take digits only and insert their separators", async () => {
    const app = await open("./forms.tsx", opts("PaymentCardForm"));
    await app.type("label:Card number", "4242424242424242");
    await app.type("label:Name on card", "Ada L");
    await app.type("label:Expiry", "0929");
    await app.type("label:CVC", "12a3");
    await app.keyboard.press("enter");
    await app.waitFor("text:card=4242 4242 4242 4242,Ada L,09/29,123");
  });

  test("a short security code is reported as such", async () => {
    const app = await open("./forms.tsx", opts("PaymentCardForm"));
    await app.type("label:CVC", "12");
    await app.press("role:button[Save card]");
    await app.waitFor("role:alert[Security code is not valid]");
  });
});
