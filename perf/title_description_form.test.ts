import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2016 TitleDescriptionForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2016" } });
  await measure(app, "2016 TitleDescriptionForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2016 TITLEDESCRIPTIONFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
