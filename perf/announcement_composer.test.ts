import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0999 AnnouncementComposer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0999" } });
  await measure(app, "0999 AnnouncementComposer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0999 ANNOUNCEMENTCOMPOSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
