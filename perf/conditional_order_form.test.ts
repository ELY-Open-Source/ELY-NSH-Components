import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0391 ConditionalOrderForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0391" } });
  await measure(app, "0391 ConditionalOrderForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0391 CONDITIONALORDERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
