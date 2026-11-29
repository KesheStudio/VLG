import { createVNode, render } from 'vue'
import type { Component } from 'vue'

export interface ShowDialogOptions {
  props?: Record<string, unknown>
  container?: HTMLElement
  removeOnClose?: boolean
  closeEvents?: string[]
}

export function showDialog<T = unknown>(
  component: Component,
  options: ShowDialogOptions = {}
): Promise<T | undefined> {
  const {
    props = {},
    container,
    removeOnClose = true,
    closeEvents = ['ok', 'close'],
  } = options

  return new Promise<T | undefined>((resolve) => {
    const el = container ?? document.createElement('div')
    if (!container) document.body.appendChild(el)

    const cleanup = (payload?: T) => {
      render(null, el)
      if (!container && removeOnClose) el.remove()
      resolve(payload)
    }

    const mergedProps: Record<string, unknown> = { ...props }
    for (const event of closeEvents) {
      const key = `on${event.charAt(0).toUpperCase()}${event.slice(1)}`
      const rawHandler = props[key]
      mergedProps[key] = (payload?: T) => {
        if (typeof rawHandler === 'function') {
          rawHandler(payload)
        }
        cleanup(payload)
      }
    }

    render(createVNode(component, mergedProps), el)
  })
}