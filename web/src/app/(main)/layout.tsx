"use client";

import { Suspense, useEffect } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/lib/auth";
import { watchDevicePush } from "@/lib/device-push";
import { AppGate } from "@/components/app-gate";
import { NavigationProvider } from "@/lib/navigation-context";
import { NotificationProvider } from "@/lib/notification-context";
import { SessionProvider } from "@/lib/session-context";
import { TopBar } from "@/components/layout/top-bar";
import { ActivityProvider } from "@/lib/activity-context";
import {
  registerServiceWorker,
  setNotificationNavigator,
} from "@/lib/sw-register";

export default function MainLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const router = useRouter();
  const { user, connectionState } = useAuth();

  useEffect(() => {
    if (user && connectionState === "online") return watchDevicePush(user.id);
  }, [user, connectionState]);

  useEffect(() => {
    registerServiceWorker();
  }, []);

  useEffect(() => {
    setNotificationNavigator((path) => router.push(path));
    return () => setNotificationNavigator(null);
  }, [router]);

  return (
    <NavigationProvider>
      <AppGate>
        <NotificationProvider>
          <Suspense>
            <SessionProvider>
              <ActivityProvider>
                <div className="flex flex-col h-[100dvh]">
                  <TopBar />
                  <div className="flex-1 overflow-hidden">
                    {children}
                  </div>
                </div>
              </ActivityProvider>
            </SessionProvider>
          </Suspense>
        </NotificationProvider>
      </AppGate>
    </NavigationProvider>
  );
}
