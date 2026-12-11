import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1914 AnnouncementPin: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1914" } });
  await measure(app, "1914 AnnouncementPin mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1914 ANNOUNCEMENTPIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
