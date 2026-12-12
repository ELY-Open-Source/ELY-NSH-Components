import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0839 SlotPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0839" } });
  await measure(app, "0839 SlotPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
