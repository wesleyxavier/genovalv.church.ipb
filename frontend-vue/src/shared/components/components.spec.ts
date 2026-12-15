import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, ref } from 'vue'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { announce } from '@/shared/composables/useAnnouncer'
import { useHighContrast } from '@/shared/composables/useHighContrast'
import { useRouteFocus } from '@/shared/composables/useRouteFocus'
import shared from '@/shared/i18n/pt-BR.json'
import FormField from './molecules/FormField.vue'
import Pagination from './molecules/Pagination.vue'
import DataTable from './organisms/DataTable.vue'
import LiveAnnouncer from './organisms/LiveAnnouncer.vue'
import Modal from './organisms/Modal.vue'
import Tabs from './organisms/Tabs.vue'

const i18n = createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': shared } })
const global = { plugins: [i18n] }
const tecla = (key: string, shiftKey = false) =>
  document.dispatchEvent(new KeyboardEvent('keydown', { key, shiftKey, cancelable: true }))

afterEach(() => (document.body.innerHTML = ''))

describe('FormField', () => {
  it('liga rótulo, obrigatoriedade, dica e erro ao controle', () => {
    const wrapper = mount(FormField, {
      props: { label: 'Nome', id: 'nome', required: true, hint: 'Dica', error: 'Obrigatório' },
      slots: { default: (attrs: Record<string, unknown>) => h('input', attrs) },
    })
    const input = wrapper.get('input')
    expect(wrapper.get('label').attributes('for')).toBe('nome')
    expect(input.attributes()).toMatchObject({
      id: 'nome',
      'aria-required': 'true',
      'aria-invalid': 'true',
      'aria-describedby': 'nome-hint nome-erro',
    })
  })
})

describe('DataTable e Pagination', () => {
  const columns = [{ key: 'nome', label: 'Nome' }]

  it('mostra tabela real, vazio e carregando', async () => {
    const wrapper = mount(DataTable, {
      props: { columns, rows: [{ id: '1', nome: 'Exemplo' }], rowKey: 'id' as never, caption: 'Membros' },
      global,
    })
    expect(wrapper.get('th').attributes('scope')).toBe('col')
    expect(wrapper.get('[role="region"]').attributes('tabindex')).toBe('0')
    expect(wrapper.text()).toContain('Exemplo')
    await wrapper.setProps({ rows: [] })
    expect(wrapper.text()).toContain('Nenhum registro encontrado')
    await wrapper.setProps({ loading: true })
    expect(wrapper.get('[role="status"]').text()).toBe('Carregando…')
  })

  it('pagina', async () => {
    const wrapper = mount(Pagination, { props: { page: 1, pageSize: 20, total: 45 }, global })
    const [anterior, proxima] = wrapper.findAll('button')
    expect(anterior!.attributes('disabled')).toBeDefined()
    await proxima!.trigger('click')
    expect(wrapper.emitted('update:page')).toEqual([[2]])
  })
})

describe('Modal', () => {
  it('prende o foco, fecha com Esc e devolve o foco ao acionador', async () => {
    const aberto = ref(false)
    const Host = defineComponent(() => () => [
      h('button', { id: 'abrir', onClick: () => (aberto.value = true) }, 'abrir'),
      h(
        Modal,
        { open: aberto.value, title: 'Título', onClose: () => (aberto.value = false) },
        { footer: () => [h('button', { id: 'ok' }, 'ok')] },
      ),
    ])
    mount(Host, { global, attachTo: document.body })
    const abrir = document.getElementById('abrir')!
    abrir.focus()
    abrir.click()
    await nextTick()
    await nextTick()
    const dialogo = document.querySelector('[role="dialog"]')!
    expect(dialogo.getAttribute('aria-modal')).toBe('true')
    const fechar = dialogo.querySelector('button')!
    const ok = document.getElementById('ok')!
    expect(document.activeElement).toBe(fechar)
    tecla('Tab', true)
    expect(document.activeElement).toBe(ok)
    tecla('Tab')
    expect(document.activeElement).toBe(fechar)
    tecla('Escape')
    await nextTick()
    expect(document.querySelector('[role="dialog"]')).toBeNull()
    expect(document.activeElement).toBe(abrir)
  })
})

describe('Tabs', () => {
  it('navega com setas e mostra o painel da aba', async () => {
    const atual = ref('a')
    const Host = defineComponent(
      () => () =>
        h(
          Tabs,
          {
            tabs: [
              { id: 'a', label: 'Dados' },
              { id: 'b', label: 'Histórico' },
            ],
            modelValue: atual.value,
            label: 'Ficha',
            'onUpdate:modelValue': (v: string) => (atual.value = v),
          },
          { a: () => 'painel a', b: () => 'painel b' },
        ),
    )
    const wrapper = mount(Host, { attachTo: document.body })
    const aba = () => wrapper.get('[aria-selected="true"]')
    await aba().trigger('keydown', { key: 'ArrowRight' })
    expect(aba().text()).toBe('Histórico')
    expect(wrapper.get('[role="tabpanel"]').text()).toBe('painel b')
    await aba().trigger('keydown', { key: 'ArrowLeft' })
    await aba().trigger('keydown', { key: 'End' })
    await aba().trigger('keydown', { key: 'Home' })
    await aba().trigger('keydown', { key: 'x' })
    expect(aba().text()).toBe('Dados')
  })
})

describe('LiveAnnouncer, alto contraste e foco de rota', () => {
  it('anuncia em regiões separadas', async () => {
    vi.useFakeTimers()
    const wrapper = mount(LiveAnnouncer)
    announce('salvo')
    announce('falhou', 'assertive')
    vi.advanceTimersByTime(100)
    await nextTick()
    expect(wrapper.get('[aria-live="polite"]').text()).toBe('salvo')
    expect(wrapper.get('[aria-live="assertive"]').text()).toBe('falhou')
    vi.useRealTimers()
  })

  it('aplica e persiste o alto contraste', () => {
    const tema = useHighContrast()
    tema.alternar()
    expect(document.documentElement.classList.contains('hc')).toBe(true)
    document.documentElement.classList.remove('hc')
    tema.restaurar()
    expect(document.documentElement.classList.contains('hc')).toBe(true)
    tema.alternar()
    expect(localStorage.getItem('genova.altoContraste')).toBe('0')
  })

  it('atualiza o título e foca o h1 na troca de página', async () => {
    const rota = (path: string, titleKey: string) => ({ path, component: {}, meta: { titleKey } })
    const router = createRouter({ history: createMemoryHistory(), routes: [rota('/', 'Início'), rota('/a', 'A')] })
    useRouteFocus(router, (key) => key)
    document.body.innerHTML = '<main><h1>Titulo</h1></main>'
    await router.push('/')
    await nextTick()
    expect(document.title).toBe('Início · Genova Church')
    expect(document.activeElement).toBe(document.body)
    await router.push('/a')
    await nextTick()
    expect(document.activeElement?.tagName).toBe('H1')
  })
})
