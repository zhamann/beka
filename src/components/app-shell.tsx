import { actions } from "astro:actions"
import { useEffect } from "react"
import { toast } from "sonner"

import { AppSidebar, MobileTabs } from "@/components/app-sidebar"
import {
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
  useSidebar,
} from "@/components/ui/sidebar"
import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import { reloadWith, takeFlash, type Undo } from "@/lib/reload"

const undoActions = {
  undoImport: actions.undoImport,
  restartRecurring: actions.restartRecurring,
  restoreSuggestion: actions.restoreSuggestion,
}

async function runUndo({ action, input }: Undo) {
  try {
    const { error } = await undoActions[action](input)
    if (error) toast.error(error.message)
    else reloadWith("Undone")
  } catch {
    toast.error("That couldn't be undone. Check your connection.")
  }
}

function Flash() {
  useEffect(() => {
    const flash = takeFlash()
    if (!flash) return
    const { undo } = flash
    toast.success(flash.message, {
      duration: undo ? 10_000 : undefined,
      action: undo && {
        label: "Undo",
        onClick: () => void runUndo(undo),
      },
    })
  }, [])
  return null
}

function NarrowDefault({ remembered }: { remembered: boolean }) {
  const { setOpen } = useSidebar()
  useEffect(() => {
    if (!remembered && matchMedia("(max-width: 1023px)").matches) setOpen(false)
  }, [remembered, setOpen])
  return null
}

export function AppShell({
  path,
  sidebarOpen,
  sidebarRemembered,
  canSignOut,
  children,
}: {
  path: string
  sidebarOpen: boolean
  sidebarRemembered: boolean
  canSignOut: boolean
  children?: React.ReactNode
}) {
  return (
    <TooltipProvider>
      <SidebarProvider defaultOpen={sidebarOpen}>
        <NarrowDefault remembered={sidebarRemembered} />
        <a
          href="#content"
          className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-lg focus:bg-background focus:px-4 focus:py-2 focus:text-sm focus:ring-2 focus:ring-ring"
        >
          Skip to content
        </a>
        <AppSidebar path={path} canSignOut={canSignOut} />
        <SidebarInset className="min-w-0">
          <div className="hidden px-4 pt-3 md:block">
            <SidebarTrigger aria-label="Toggle sidebar" />
          </div>
          {children}
          <MobileTabs path={path} />
          <Toaster
            mobileOffset={{
              bottom: "calc(5.5rem + env(safe-area-inset-bottom))",
            }}
          />
          <Flash />
        </SidebarInset>
      </SidebarProvider>
    </TooltipProvider>
  )
}
