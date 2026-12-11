import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0005 SplitButton: opens its menu and picks", async () => {
  const app = await open("../App.tsx", { storage: { page: "0005" } });
  await app.press("0005 SPLITBUTTON");
  await measure(app, "0005 SplitButton menu", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("EXPORT >> nth=0");
      await app.press("label:MORE ACTIONS >> nth=0");
      await app.waitFor("EXPORT AS CSV");
      await app.press("EXPORT AS CSV");
      await app.wait(300);
    }
  });
}, 60_000);
