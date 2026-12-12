import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0727 PickList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0727" } });
  await measure(app, "0727 PickList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
