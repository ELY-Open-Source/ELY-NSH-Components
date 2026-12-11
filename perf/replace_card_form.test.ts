import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0521 ReplaceCardForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0521" } });
  await measure(app, "0521 ReplaceCardForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0521 REPLACECARDFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
