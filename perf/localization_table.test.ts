import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2182 LocalizationTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2182" } });
  await measure(app, "2182 LocalizationTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2182 LOCALIZATIONTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
