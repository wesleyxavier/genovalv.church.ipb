<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { formatarCentavos, formatarData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import { ebdDeps, tradutor } from '../deps'
import { useClasseViewModel } from '../viewmodels/useClasse.viewmodel'

const { t } = useI18n()
const classeId = String(useRoute().params.id)
const {
  classe,
  historico,
  busca,
  sugestoes,
  carregando,
  ocupado,
  erro,
  removendo,
  gerencia,
  registra,
  carregar,
  matricular,
  confirmarRemocao,
} = useClasseViewModel({ repo: ebdDeps.repo, session, tr: tradutor, classeId })
onMounted(carregar)

const botao = 'inline-flex min-h-12 items-center justify-center gap-2 rounded-lg border px-4 text-sm font-semibold'
</script>

<template>
  <RouterLink to="/ebd" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('ebd.voltar') }}
  </RouterLink>
  <p v-if="erro" class="mb-3 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ classe?.nome ?? t('ebd.classe.title') }}</h1>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <template v-if="classe">
    <p class="text-muted">
      <span v-if="classe.faixa_etaria">{{ classe.faixa_etaria }} · </span>
      {{ t('ebd.classes.professor', { nome: classe.professor_nome }) }} · {{ t('ebd.classes.alunos', classe.total_alunos) }}
    </p>
    <div class="my-4 flex flex-wrap gap-3">
      <RouterLink v-if="registra && classe.ativa" :to="`/ebd/${classeId}/chamada`" :class="[botao, 'border-brand bg-brand text-on-brand']">
        {{ t('ebd.classes.fazerChamada') }}
      </RouterLink>
      <RouterLink :to="`/ebd/${classeId}/folha`" :class="[botao, 'border-line-strong bg-surface']">{{ t('ebd.chamada.folha') }}</RouterLink>
      <RouterLink v-if="gerencia" :to="`/ebd/${classeId}/editar`" :class="[botao, 'border-line-strong bg-surface']">
        {{ t('ebd.classe.editar') }}
      </RouterLink>
    </div>

    <div class="grid gap-4 lg:grid-cols-[3fr_2fr] lg:items-start">
      <Card :title="t('ebd.classe.alunos')" icon="users">
        <div v-if="gerencia" class="mb-4 border-b border-line pb-4">
          <FormField v-slot="attrs" :label="t('ebd.classe.adicionar')" :hint="t('ebd.classe.adicionarAjuda')">
            <input v-bind="attrs" v-model="busca" type="search" autocomplete="off" />
          </FormField>
          <ul v-if="sugestoes.length" class="mt-2 flex flex-col gap-2" :aria-label="t('ebd.classe.sugestoes')">
            <li v-for="pessoa in sugestoes" :key="pessoa.id" class="flex items-center justify-between gap-2 rounded-lg border border-line p-2">
              <span class="min-w-0">{{ pessoa.nome_completo }}</span>
              <AppButton
                :disabled="ocupado"
                :aria-label="t('ebd.classe.matricularNome', { nome: pessoa.nome_completo })"
                @click="matricular(pessoa)"
              >
                {{ t('ebd.classe.matricular') }}
              </AppButton>
            </li>
          </ul>
        </div>

        <EmptyState v-if="!classe.alunos.length" icon="users" :title="t('ebd.chamada.semAlunos')" />
        <ul v-else class="flex flex-col divide-y divide-line" :aria-label="t('ebd.classe.alunos')">
          <li v-for="aluno in classe.alunos" :key="aluno.membro_id" class="flex min-h-14 items-center gap-3 py-1">
            <Avatar :nome="aluno.nome" />
            <span class="min-w-0 flex-1 font-semibold">{{ aluno.nome }}</span>
            <AppButton
              v-if="gerencia"
              variant="ghost"
              :aria-label="t('ebd.classe.removerNome', { nome: aluno.nome })"
              @click="removendo = aluno"
            >
              {{ t('ebd.classe.remover') }}
            </AppButton>
          </li>
        </ul>
      </Card>

      <Card :title="t('ebd.classe.historico')" icon="calendar">
        <p v-if="!historico.length" class="text-muted">{{ t('ebd.classe.semHistorico') }}</p>
        <ul v-else class="flex flex-col divide-y divide-line">
          <li v-for="h in historico" :key="h.data_aula">
            <component
              :is="registra ? 'RouterLink' : 'div'"
              :to="registra ? `/ebd/${classeId}/chamada?data=${h.data_aula}` : undefined"
              class="flex min-h-14 items-center justify-between gap-2 py-1"
            >
              <span class="font-semibold">{{ formatarData(h.data_aula) }}</span>
              <span class="text-right text-sm text-muted">
                {{ t('ebd.chamada.contagem', { presentes: h.presentes, total: h.total }) }}
                <span v-if="h.oferta_centavos" class="block">{{ formatarCentavos(h.oferta_centavos) }}</span>
              </span>
            </component>
          </li>
        </ul>
      </Card>
    </div>
  </template>

  <Modal :open="removendo !== null" :title="t('ebd.classe.removerTitulo')" @close="removendo = null">
    <p>{{ t('ebd.classe.removerTexto', { nome: removendo?.nome ?? '' }) }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="removendo = null">{{ t('ebd.cancelar') }}</AppButton>
      <AppButton variant="danger" :loading="ocupado" @click="confirmarRemocao">{{ t('ebd.classe.remover') }}</AppButton>
    </template>
  </Modal>
</template>
