<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { formatarCentavos, formatarData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import { celulasRepo, tradutor } from '../deps'
import { useCelulaViewModel } from '../viewmodels/useCelula.viewmodel'

const { t } = useI18n()
const celulaId = String(useRoute().params.id)
const vm = useCelulaViewModel({ repo: celulasRepo, session, tr: tradutor, celulaId })
const { celula, reunioes, busca, sugestoes, removendo, carregando, ocupado, erro, gerencia, registra } = vm
onMounted(vm.carregar)

const botao = 'inline-flex min-h-12 items-center justify-center gap-2 rounded-lg border px-4 text-sm font-semibold'
</script>

<template>
  <RouterLink to="/celulas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('celulas.voltar') }}
  </RouterLink>
  <p v-if="erro" class="mb-3 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ celula?.nome ?? t('celulas.detalhe.title') }}</h1>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <template v-if="celula">
    <p class="text-muted">
      {{ t('celulas.quando', { dia: t(`celulas.dias.${celula.dia_semana}`), horario: celula.horario, anfitriao: celula.anfitriao_nome }) }}
      · {{ t('celulas.lider', { nome: celula.lider_nome }) }}
    </p>
    <div class="my-4 flex flex-wrap gap-3">
      <RouterLink v-if="registra && celula.ativa" :to="`/celulas/${celulaId}/reuniao`" :class="[botao, 'border-brand bg-brand text-on-brand']">
        {{ t('celulas.registrar') }}
      </RouterLink>
      <RouterLink v-if="gerencia" :to="`/celulas/${celulaId}/editar`" :class="[botao, 'border-line-strong bg-surface']">
        {{ t('celulas.detalhe.editar') }}
      </RouterLink>
    </div>

    <div class="grid items-start gap-4 lg:grid-cols-2">
      <Card :title="t('celulas.detalhe.historico')" icon="calendar">
        <p v-if="!reunioes.length" class="text-sm text-muted">{{ t('celulas.detalhe.semReunioes') }}</p>
        <ul v-else>
          <li v-for="r in reunioes" :key="r.id" class="border-b border-line py-2" data-testid="reuniao">
            <div class="flex items-center justify-between gap-2">
              <div>
                <p class="font-semibold">{{ formatarData(r.data_reuniao) }}</p>
                <p class="text-sm text-muted">
                  {{ t('celulas.detalhe.resumo', { presentes: r.presentes_qtd, visitantes: r.visitantes_qtd, oferta: formatarCentavos(r.oferta_centavos) }) }}
                </p>
              </div>
              <RouterLink
                v-if="registra && celula.ativa"
                :to="`/celulas/${celulaId}/reuniao?data=${r.data_reuniao}`"
                class="inline-flex min-h-11 min-w-11 items-center text-sm font-semibold text-accent-strong"
                :aria-label="t('celulas.detalhe.corrigirDe', { data: formatarData(r.data_reuniao) })"
              >
                {{ t('celulas.detalhe.corrigir') }}
              </RouterLink>
            </div>
            <p v-if="r.pedidos_oracao" class="mt-1 text-sm whitespace-pre-line">{{ r.pedidos_oracao }}</p>
          </li>
        </ul>
      </Card>

      <Card :title="t('celulas.detalhe.participantes')" icon="users">
        <template v-if="gerencia">
          <FormField v-slot="attrs" class="mb-2" :label="t('celulas.detalhe.buscar')" :hint="t('celulas.detalhe.buscarAjuda')">
            <input v-bind="attrs" v-model="busca" type="search" autocomplete="off" />
          </FormField>
          <ul v-if="sugestoes.length" class="mb-3 rounded-lg border border-line-strong">
            <li v-for="p in sugestoes" :key="p.id">
              <button
                type="button"
                class="flex min-h-11 w-full items-center gap-2 px-3 text-left text-sm font-semibold hover:bg-accent-soft"
                :aria-label="t('celulas.detalhe.adicionar', { nome: p.nome_completo })"
                :disabled="ocupado"
                @click="vm.adicionar(p)"
              >
                <span aria-hidden="true">+</span> {{ p.nome_completo }}
              </button>
            </li>
          </ul>
        </template>
        <p v-if="!celula.membros.length" class="text-sm text-muted">{{ t('celulas.detalhe.semParticipantes') }}</p>
        <ul v-else>
          <li v-for="m in celula.membros" :key="m.membro_id" class="flex items-center gap-3 border-b border-line py-1.5">
            <Avatar :nome="m.nome" />
            <span class="min-w-0 flex-1 text-sm font-semibold">{{ m.nome }}</span>
            <AppButton v-if="gerencia" variant="ghost" :aria-label="t('celulas.detalhe.removerDe', { nome: m.nome })" @click="removendo = m">
              {{ t('celulas.detalhe.remover') }}
            </AppButton>
          </li>
        </ul>
      </Card>
    </div>
  </template>

  <Modal :open="Boolean(removendo)" :title="t('celulas.detalhe.removerTitulo')" @close="removendo = null">
    <p v-if="removendo" class="text-sm">{{ t('celulas.detalhe.removerTexto', { nome: removendo.nome }) }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="removendo = null">{{ t('celulas.cancelar') }}</AppButton>
      <AppButton variant="danger" @click="vm.confirmarRemocao">{{ t('celulas.detalhe.remover') }}</AppButton>
    </template>
  </Modal>
</template>
