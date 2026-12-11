import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1990 SeasonPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1990" } });
  await measure(app, "1990 SeasonPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1990 SEASONPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
