<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import Tabs from '@/shared/components/organisms/Tabs.vue'
import { formatarData, formatarDataHora } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import ErroMensagem from '../components/ErroMensagem.vue'
import FamiliaForm from '../components/FamiliaForm.vue'
import LinkBotao from '../components/LinkBotao.vue'
import ListaDados from '../components/ListaDados.vue'
import Situacao from '../components/Situacao.vue'
import { createMembrosRepository } from '../repository/membros.repository'
import { formatarCpf, formatarTelefone } from '../use-cases/membros'
import { useConviteViewModel } from '../viewmodels/useConvite.viewmodel'
import { useMembroFichaViewModel } from '../viewmodels/useMembroFicha.viewmodel'

const { t, te } = useI18n()
const id = String(useRoute().params.id)
const repo = createMembrosRepository(api)
const tr = { t: (key: string, params?: Record<string, unknown>) => t(key, params ?? {}), te }
const { ficha, completa, acoes, carregando, erro, aba, pendente, ciente, podeConfirmar, enviando, carregar, confirmar } =
  useMembroFichaViewModel({ repo, session, tr, id })
const { convite, erro: erroConvite, convidando, convidar } = useConviteViewModel({ repo, tr, id })
onMounted(carregar)

const abas = computed(() =>
  ['dados', 'familia', 'vinculos', 'privacidade'].map((aba) => ({ id: aba, label: t(`membros.ficha.${aba}`) })),
)
const ou = (valor: string) => valor || t('membros.campos.naoInformado')

const basicos = computed(() => {
  const m = ficha.value!
  return [
    { rotulo: t('membros.campos.nomeExibicao'), valor: m.nome_exibicao },
    { rotulo: t('membros.campos.vinculo'), valor: t(`membros.vinculos.${m.vinculo}`) },
    { rotulo: t('membros.campos.perfil'), valor: t(`common.perfis.${m.perfil}`) },
  ]
})
const dados = computed(() => {
  const m = completa.value!
  return [
    { rotulo: t('membros.campos.email'), valor: ou(m.email ?? '') },
    { rotulo: t('membros.campos.telefone'), valor: ou(formatarTelefone(m.telefone)) },
    { rotulo: t('membros.campos.dataNascimento'), valor: ou(formatarData(m.data_nascimento ?? '')) },
    { rotulo: t('membros.campos.cpf'), valor: ou(formatarCpf(m.cpf)) },
    { rotulo: t('membros.campos.dataBatismo'), valor: ou(formatarData(m.data_batismo ?? '')) },
    ...basicos.value,
  ]
})
const vinculos = computed(() => {
  const v = completa.value!.vinculos
  const nenhum = t('membros.ficha.semVinculo')
  return (['turmas', 'celulas', 'ministerios'] as const).map((tipo) => ({
    rotulo: t(`membros.ficha.${tipo}`),
    valor: v[tipo].join(', ') || nenhum,
  }))
})
const privacidade = computed(() => {
  const m = completa.value!
  return [
    {
      rotulo: t('membros.ficha.consentimento'),
      valor: t('membros.ficha.consentimentoValor', {
        versao: m.consentimento_lgpd_versao,
        data: formatarDataHora(m.consentimento_lgpd_em),
      }),
    },
    {
      rotulo: t('membros.ficha.retencao'),
      valor: m.retencao_ate ? formatarDataHora(m.retencao_ate) : t('membros.ficha.semRetencao'),
    },
    ...(m.anonimizado_em
      ? [{ rotulo: t('membros.ficha.anonimizadoEm'), valor: formatarDataHora(m.anonimizado_em) }]
      : []),
  ]
})
</script>

<template>
  <RouterLink to="/membros" class="mb-3 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('membros.voltar') }}
  </RouterLink>

  <ErroMensagem :erro="erro ?? erroConvite" />

  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
  <h1 v-if="!ficha" class="text-2xl font-extrabold text-ink">{{ t('membros.ficha.title') }}</h1>

  <template v-else>
    <Card class="mb-4">
      <div class="flex flex-wrap items-center gap-4">
        <Avatar :nome="ficha.nome_completo" size="lg" />
        <div class="min-w-0 flex-1 basis-48">
          <h1 class="text-2xl font-extrabold break-words text-ink">{{ ficha.nome_completo }}</h1>
          <p v-if="completa" class="text-muted">{{ t('membros.ficha.desde', { ano: completa.created_at.slice(0, 4) }) }}</p>
          <div class="mt-2 flex flex-wrap gap-2">
            <Situacao :vinculo="ficha.vinculo" :ativo="ficha.ativo" />
            <StatusTag v-if="completa?.anonimizado_em" icon="lock">{{ t('membros.anonimizado') }}</StatusTag>
          </div>
        </div>
        <div class="flex flex-wrap gap-3">
          <AppButton v-if="acoes?.convidar" variant="secondary" :loading="convidando" @click="convidar">
            {{ t('membros.convite.acao') }}
          </AppButton>
          <LinkBotao v-if="acoes?.editar" :to="`/membros/${id}/editar`">{{ t('membros.ficha.editar') }}</LinkBotao>
        </div>
      </div>
      <div v-if="convite" class="mt-4 rounded-lg bg-accent-soft p-3 text-sm text-ink">
        <p class="font-semibold">{{ t('membros.convite.criado') }}</p>
        <template v-if="convite.link_simulado">
          <p>{{ t('membros.convite.simulado') }}</p>
          <RouterLink :to="convite.link_simulado" class="inline-flex min-h-11 items-center rounded-lg font-semibold text-accent-strong underline underline-offset-4">
            {{ t('membros.convite.abrir') }}
          </RouterLink>
        </template>
      </div>
    </Card>

    <Card v-if="!completa">
      <ListaDados :itens="basicos" />
      <p class="mt-4 flex items-start gap-2 text-sm text-muted">
        <AppIcon name="lock" :size="16" />
        {{ t('membros.ficha.restrito') }}
      </p>
    </Card>

    <Tabs v-else v-model="aba" :tabs="abas" :label="t('membros.ficha.abas')">
      <template #dados>
        <Card>
          <ListaDados :itens="dados" />
          <p class="mt-4 flex items-start gap-2 text-sm text-muted">
            <AppIcon name="shield" :size="16" />
            {{ t('membros.ficha.auditado') }}
          </p>
        </Card>
      </template>
      <template #familia>
        <Card>
          <p v-if="!completa.familia" class="text-muted">{{ t('membros.ficha.semFamilia') }}</p>
          <template v-else>
            <p class="text-lg font-bold text-ink">{{ completa.familia }}</p>
            <p v-if="!completa.vinculos.familiares.length" class="text-muted">{{ t('membros.ficha.semFamiliares') }}</p>
            <ul v-else :aria-label="t('membros.ficha.familiares')" class="mt-2 flex flex-col divide-y divide-line">
              <li v-for="(familiar, indice) in completa.vinculos.familiares" :key="indice" class="flex items-center gap-3 py-2">
                <Avatar :nome="familiar" />
                <span class="font-semibold text-ink">{{ familiar }}</span>
              </li>
            </ul>
          </template>
          <FamiliaForm v-if="acoes?.familia" :id="id" :atual="completa.familia_id" @salva="carregar" />
        </Card>
      </template>
      <template #vinculos>
        <Card><ListaDados :itens="vinculos" /></Card>
      </template>
      <template #privacidade>
        <Card>
          <ListaDados :itens="privacidade" />
          <div class="mt-5 flex flex-wrap gap-3">
            <LinkBotao v-if="acoes?.exportar" :to="`/membros/${id}/exportacao`" variant="secondary">
              {{ t('membros.ficha.exportar') }}
            </LinkBotao>
            <AppButton v-if="acoes?.inativar" variant="secondary" @click="pendente = 'inativacao'">
              {{ t('membros.ficha.inativar') }}
            </AppButton>
            <AppButton v-if="acoes?.reativar" variant="secondary" @click="pendente = 'reativacao'">
              {{ t('membros.ficha.reativar') }}
            </AppButton>
            <AppButton v-if="acoes?.anonimizar" variant="danger" @click="pendente = 'anonimizacao'">
              {{ t('membros.ficha.anonimizar') }}
            </AppButton>
          </div>
        </Card>
      </template>
    </Tabs>
  </template>

  <Modal :open="pendente !== null" :title="pendente ? t(`membros.confirmacao.${pendente}.titulo`) : ''" @close="pendente = null">
    <template v-if="pendente">
      <p>{{ t(`membros.confirmacao.${pendente}.texto`, { nome: ficha?.nome_completo }) }}</p>
      <label v-if="pendente === 'anonimizacao'" class="mt-4 flex min-h-11 cursor-pointer items-center gap-3 font-semibold">
        <input v-model="ciente" type="checkbox" class="size-5 shrink-0 accent-brand" />
        {{ t('membros.confirmacao.ciente') }}
      </label>
    </template>
    <template #footer>
      <AppButton variant="secondary" @click="pendente = null">{{ t('membros.confirmacao.cancelar') }}</AppButton>
      <AppButton
        v-if="pendente"
        :variant="pendente === 'anonimizacao' ? 'danger' : 'primary'"
        :disabled="!podeConfirmar"
        :loading="enviando"
        @click="confirmar"
      >
        {{ t(`membros.confirmacao.${pendente}.confirmar`) }}
      </AppButton>
    </template>
  </Modal>
</template>
