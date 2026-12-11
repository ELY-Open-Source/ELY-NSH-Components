import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0181 Dialog: opens and closes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0181" } });
  await app.press("0181 DIALOG");
  await measure(app, "0181 Dialog open and close", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("DELETE RECORD");
      await app.waitFor("CANCEL");
      await app.press("CANCEL");
      await app.wait(300);
    }
  });
}, 60_000);
