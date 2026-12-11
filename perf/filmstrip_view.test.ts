import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1435 FilmstripView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1435" } });
  await measure(app, "1435 FilmstripView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1435 FILMSTRIPVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
