import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0070 NumberDisplay: rolls its digits", async () => {
  const app = await open("../App.tsx", { storage: { page: "0070" } });
  await app.press("0070 NUMBERDISPLAY");
  await measure(app, "0070 NumberDisplay roll", async () => {
    await app.wait(4200);
  });
}, 60_000);
