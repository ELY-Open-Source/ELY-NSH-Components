import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0049 NumberField: cycles the unit key", async () => {
  const app = await open("../App.tsx", { storage: { page: "0049" } });
  await app.press("0049 NUMBERFIELD");
  await measure(app, "0049 NumberField unit cycle", async () => {
    for (let i = 0; i < 8; i++) {
      await app.press("label:/^DELAY TIME /");
      await app.wait(100);
    }
  });
}, 60_000);
