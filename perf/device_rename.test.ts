import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1607 DeviceRename: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1607" } });
  await measure(app, "1607 DeviceRename theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
