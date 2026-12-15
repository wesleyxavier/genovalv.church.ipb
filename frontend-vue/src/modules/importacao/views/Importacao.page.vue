<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { uuidv7 } from '@/shared/helpers/uuid'
import { session } from '@/shared/session/session'
import { analisarNoWorker, estaOnline, importacaoRepo, retomada, tradutor } from '../deps'
import { useImportacaoViewModel } from '../viewmodels/useImportacao.viewmodel'

/** Linhas mostradas no relatório prévio; o restante é só contado. */
const MAX_REJEITADAS = 100
const MAX_VALIDAS = 5

const { t } = useI18n()
const router = useRouter()
const online = useOnline()
const vm = useImportacaoViewModel({
  repo: importacaoRepo,
  tr: tradutor,
  pode: (acao) => session.pode(acao),
  analisar: analisarNoWorker,
  retomada,
  gerarId: () => uuidv7(),
  agora: () => new Date(),
  online: estaOnline,
})
const {
  tipos,
  passo,
  tipo,
  arquivo,
  analisando,
  erroArquivo,
  conferencia,
  retomando,
  enviados,
  totalDeLotes,
  totais,
  concluido,
  recusadas,
  enviando,
  erro,
} = vm

const passos = ['arquivo', 'conferencia', 'concluir'] as const
const arrastando = ref(false)
const semCpf = computed(() =>
  conferencia.value?.tipo === 'MEMBROS' ? conferencia.value.registros.filter((r) => !r.cpf).length : 0,
)

// Ao trocar de etapa, o foco vai para o título dela.
const painel = useTemplateRef<HTMLElement>('painel')
watch(passo, async () => {
  await nextTick()
  painel.value?.querySelector('h2')?.focus()
})

const escolher = (e: Event) => vm.escolherArquivo((e.target as HTMLInputElement).files?.[0] ?? null)
function soltar(e: DragEvent) {
  arrastando.value = false
  vm.escolherArquivo(e.dataTransfer?.files[0] ?? null)
}
function cancelar() {
  vm.reiniciar()
  router.push('/')
}
const rotuloValida = (r: Record<string, string | number>) =>
  String(r.nome_completo ?? `${r.fundo} ${r.competencia}`)
</script>

<template>
  <PageHeader :title="t('importacao.title')" :subtitle="t('importacao.descricao')" />

  <ol :aria-label="t('importacao.passos.rotulo')" class="mb-5 flex max-w-2xl items-center gap-2 text-sm">
    <li
      v-for="(nome, i) in passos"
      :key="nome"
      class="flex items-center gap-2 last:flex-none"
      :class="i < 2 && 'flex-1'"
      :aria-current="passo === i + 1 ? 'step' : undefined"
    >
      <span
        class="flex size-7 shrink-0 items-center justify-center rounded-full border font-bold"
        :class="passo >= i + 1 ? 'border-brand bg-brand text-on-brand' : 'border-line-strong bg-surface text-muted'"
        aria-hidden="true"
      >
        {{ i + 1 }}
      </span>
      <span :class="passo === i + 1 ? 'font-bold text-ink' : 'text-muted'">{{ t(`importacao.passos.${nome}`) }}</span>
      <span v-if="passo > i + 1" class="sr-only">{{ t('importacao.passos.feito') }}</span>
      <span v-if="i < 2" class="h-px flex-1 bg-line-strong" aria-hidden="true"></span>
    </li>
  </ol>

  <p v-if="!online" class="mb-4 flex max-w-2xl items-center gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
    <AppIcon name="alert" /> {{ t('importacao.offline') }}
  </p>

  <div ref="painel" class="max-w-2xl">
    <form v-if="passo === 1" class="flex flex-col gap-4" novalidate @submit.prevent="vm.conferir">
      <Card>
        <div class="flex flex-col gap-4">
          <h2 tabindex="-1" class="sr-only">{{ t('importacao.passos.arquivo') }}</h2>
          <fieldset v-if="tipos.length > 1">
            <legend class="mb-1.5 text-sm font-semibold">{{ t('importacao.tipo.legenda') }}</legend>
            <div class="grid grid-cols-2 gap-3">
              <label
                v-for="opcao in tipos"
                :key="opcao"
                class="flex min-h-12 cursor-pointer items-center justify-center gap-2 rounded-lg border font-semibold"
                :class="tipo === opcao ? 'border-2 border-brand bg-accent-soft' : 'border-line-strong bg-surface'"
              >
                <input type="radio" name="tipo" :value="opcao" :checked="tipo === opcao" @change="vm.escolherTipo(opcao)" />
                {{ t(`importacao.tipo.${opcao}`) }}
              </label>
            </div>
          </fieldset>

          <!-- Arrastar é atalho: o campo de arquivo dentro do rótulo cobre teclado e clique. -->
          <!-- eslint-disable-next-line vuejs-accessibility/no-static-element-interactions -->
          <label
            class="relative flex cursor-pointer flex-col items-center gap-1 rounded-xl border-2 border-dashed p-8 text-center focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-accent"
            :class="arrastando ? 'border-brand bg-accent-soft' : 'border-line-strong bg-surface'"
            @dragover.prevent="arrastando = true"
            @dragleave="arrastando = false"
            @drop.prevent="soltar"
          >
            <span class="text-accent"><AppIcon name="upload" :size="40" /></span>
            <span class="font-semibold">{{ t('importacao.arquivo.arraste') }}</span>
            <span class="text-muted">{{ t('importacao.arquivo.selecione') }}</span>
            <input
              type="file"
              accept=".csv,.xlsx"
              class="absolute inset-0 cursor-pointer opacity-0"
              :aria-label="t('importacao.arquivo.rotulo')"
              :aria-invalid="erroArquivo ? true : undefined"
              :aria-describedby="erroArquivo ? 'erro-arquivo ajuda-arquivo' : 'ajuda-arquivo'"
              @change="escolher"
            />
          </label>
          <p v-if="arquivo" class="flex items-center gap-2 break-all text-sm font-semibold">
            <AppIcon name="check" /> {{ t('importacao.arquivo.escolhido', { nome: arquivo.name }) }}
          </p>
          <p v-if="erroArquivo" id="erro-arquivo" role="alert" class="flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-semibold text-danger">
            <AppIcon name="alert" /> {{ t(erroArquivo.key, erroArquivo.params) }}
          </p>
          <div id="ajuda-arquivo" class="text-sm text-muted">
            <p>{{ t(`importacao.arquivo.colunas.${tipo}`) }}</p>
            <p>{{ t('importacao.arquivo.limites') }}</p>
          </div>
          <p class="text-center text-sm">
            <a
              :href="`/modelos/modelo-${tipo.toLowerCase()}.csv`"
              :download="`modelo-${tipo.toLowerCase()}.csv`"
              class="inline-flex min-h-11 items-center font-semibold text-accent-strong underline"
            >
              {{ t('importacao.arquivo.baixarModelo', { tipo: t(`importacao.tipo.${tipo}`).toLowerCase() }) }}
            </a>
          </p>
        </div>
      </Card>
      <p v-if="analisando" role="status" class="text-muted">{{ t('importacao.arquivo.analisando') }}</p>
      <div class="flex justify-end gap-3">
        <AppButton variant="secondary" @click="cancelar">{{ t('importacao.cancelar') }}</AppButton>
        <AppButton type="submit" :loading="analisando" :disabled="!online">{{ t('importacao.proximo') }}</AppButton>
      </div>
    </form>

    <div v-else-if="passo === 2 && conferencia" class="flex flex-col gap-4">
      <Card>
        <div class="flex flex-col gap-4">
          <h2 tabindex="-1" class="text-lg font-bold">{{ t('importacao.conferencia.titulo') }}</h2>
          <dl class="grid grid-cols-2 gap-3 text-center">
            <div class="rounded-lg bg-accent-soft p-3" data-testid="validas">
              <dt class="text-sm font-semibold text-accent-strong">{{ t('importacao.conferencia.validas') }}</dt>
              <dd class="text-3xl font-extrabold">{{ conferencia.registros.length }}</dd>
            </div>
            <div class="rounded-lg bg-gold-soft p-3" data-testid="rejeitadas">
              <dt class="text-sm font-semibold text-gold-ink">{{ t('importacao.conferencia.rejeitadas') }}</dt>
              <dd class="text-3xl font-extrabold">{{ conferencia.rejeitadas.length }}</dd>
            </div>
          </dl>
          <p class="text-sm text-muted">{{ t('importacao.conferencia.nadaEnviado') }}</p>
          <p v-if="retomando" class="rounded-lg bg-accent-soft p-3 text-sm font-semibold">
            {{ t('importacao.conferencia.retomada') }}
          </p>
          <p v-if="semCpf" class="rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
            {{ t('importacao.conferencia.semCpf', { quantidade: semCpf }) }}
          </p>

          <section v-if="conferencia.rejeitadas.length" aria-labelledby="titulo-rejeitadas">
            <h3 id="titulo-rejeitadas" class="mb-2 text-sm font-bold">{{ t('importacao.conferencia.listaRejeitadas') }}</h3>
            <div class="max-h-72 overflow-y-auto rounded-lg border border-line" tabindex="0" role="group" aria-labelledby="titulo-rejeitadas">
              <ul class="divide-y divide-line">
                <li v-for="r in conferencia.rejeitadas.slice(0, MAX_REJEITADAS)" :key="r.linha" class="p-3 text-sm">
                  <p class="break-words font-semibold">
                    {{ t('importacao.conferencia.linha', { linha: r.linha }) }} · {{ r.rotulo }}
                  </p>
                  <p v-for="p in r.problemas" :key="p.campo + p.codigo" class="flex items-start gap-1.5 text-danger">
                    <AppIcon name="alert" :size="16" /> {{ p.campo }}: {{ t(`errors.${p.codigo}`) }}
                  </p>
                </li>
              </ul>
              <p v-if="conferencia.rejeitadas.length > MAX_REJEITADAS" class="p-3 text-sm text-muted">
                {{ t('importacao.conferencia.mais', { quantidade: conferencia.rejeitadas.length - MAX_REJEITADAS }) }}
              </p>
            </div>
          </section>

          <section v-if="conferencia.registros.length" aria-labelledby="titulo-validas">
            <h3 id="titulo-validas" class="mb-2 text-sm font-bold">{{ t('importacao.conferencia.listaValidas') }}</h3>
            <ul class="divide-y divide-line rounded-lg border border-line">
              <li v-for="r in conferencia.registros.slice(0, MAX_VALIDAS)" :key="r.linha" class="break-words p-3 text-sm">
                {{ t('importacao.conferencia.linha', { linha: r.linha }) }} · {{ rotuloValida(r) }}
              </li>
            </ul>
            <p v-if="conferencia.registros.length > MAX_VALIDAS" class="mt-1 text-sm text-muted">
              {{ t('importacao.conferencia.mais', { quantidade: conferencia.registros.length - MAX_VALIDAS }) }}
            </p>
          </section>
        </div>
      </Card>
      <div class="flex flex-wrap justify-end gap-3">
        <AppButton variant="secondary" @click="vm.voltar">{{ t('importacao.voltar') }}</AppButton>
        <AppButton :disabled="!online || !conferencia.registros.length" @click="vm.importar">
          {{ t('importacao.conferencia.importar', { quantidade: conferencia.registros.length }) }}
        </AppButton>
      </div>
    </div>

    <div v-else class="flex flex-col gap-4">
      <Card>
        <div class="flex flex-col gap-4">
          <h2 tabindex="-1" class="text-lg font-bold">{{ t('importacao.envio.titulo') }}</h2>
          <div>
            <progress
              class="h-3 w-full appearance-none overflow-hidden rounded-full [&::-moz-progress-bar]:bg-accent [&::-webkit-progress-bar]:bg-accent-soft [&::-webkit-progress-value]:bg-accent"
              :max="totalDeLotes"
              :value="enviados.length"
              :aria-label="t('importacao.envio.barra')"
            ></progress>
            <p class="text-sm font-semibold" data-testid="progresso">
              {{ t('importacao.envio.progresso', { feitos: enviados.length, total: totalDeLotes }) }}
            </p>
          </div>
          <p v-if="enviando" role="status" class="text-muted">{{ t('importacao.envio.enviando') }}</p>

          <p v-if="concluido" class="flex items-start gap-2 rounded-lg bg-accent-soft p-3 font-semibold">
            <AppIcon name="check" /> {{ t('importacao.envio.concluido', { ...totais }) }}
          </p>

          <div v-if="erro" role="alert" class="flex flex-col gap-2 rounded-lg bg-danger-soft p-3 text-sm">
            <p class="flex items-start gap-2 font-bold text-danger">
              <AppIcon name="alert" /> {{ t('importacao.envio.interrompida') }} {{ t(erro.key, erro.params) }}
            </p>
            <ul v-if="recusadas.length" class="list-inside list-disc">
              <li v-for="(r, i) in recusadas.slice(0, MAX_REJEITADAS)" :key="i">
                {{ t('importacao.conferencia.linha', { linha: r.linha }) }}: {{ t(`errors.${r.codigo}`, { linha: r.linha }) }}
              </li>
            </ul>
            <p v-if="enviados.length">
              {{
                t('importacao.envio.gravadas', {
                  primeira: enviados[0]!.primeiraLinha,
                  ultima: enviados[enviados.length - 1]!.ultimaLinha,
                })
              }}
              {{ t('importacao.envio.corrigir') }}
            </p>
            <p v-else>{{ t('importacao.envio.nenhuma') }}</p>
          </div>

          <dl v-if="enviados.length" class="grid grid-cols-2 gap-3 text-center">
            <div class="rounded-lg border border-line p-3" data-testid="incluidos">
              <dt class="text-sm font-semibold text-muted">{{ t('importacao.envio.incluidos') }}</dt>
              <dd class="text-3xl font-extrabold">{{ totais.inseridos }}</dd>
            </div>
            <div class="rounded-lg border border-line p-3" data-testid="ignorados">
              <dt class="text-sm font-semibold text-muted">{{ t('importacao.envio.ignorados') }}</dt>
              <dd class="text-3xl font-extrabold">{{ totais.ignorados }}</dd>
            </div>
          </dl>
        </div>
      </Card>
      <div class="flex flex-wrap justify-end gap-3">
        <AppButton v-if="!concluido" variant="secondary" :disabled="enviando" @click="vm.reiniciar">
          {{ t('importacao.cancelar') }}
        </AppButton>
        <AppButton v-if="erro" :disabled="!online" :loading="enviando" @click="vm.importar">
          {{ t('importacao.envio.retomar') }}
        </AppButton>
        <AppButton v-if="concluido" @click="vm.reiniciar">{{ t('importacao.envio.nova') }}</AppButton>
      </div>
    </div>
  </div>
</template>
