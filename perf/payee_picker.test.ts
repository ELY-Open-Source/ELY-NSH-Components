import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0495 PayeePicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0495" } });
  await measure(app, "0495 PayeePicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
