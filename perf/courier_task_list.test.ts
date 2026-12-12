import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0779 CourierTaskList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0779" } });
  await measure(app, "0779 CourierTaskList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
