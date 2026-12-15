<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { dataDeHoje, formatarCentavos, formatarData } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { createAdministracaoRepository } from '../repository/administracao.repository'
import { rotuloDoMes } from '../use-cases/administracao'
import { useRelatoriosViewModel } from '../viewmodels/useRelatorios.viewmodel'

const { t, te } = useI18n()
const { meses, mes, dados, carregando, erro, carregar } = useRelatoriosViewModel({
  repo: createAdministracaoRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
  hoje: dataDeHoje(new Date()),
})
onMounted(carregar)
const exportar = () => window.print()
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <PageHeader :title="t('administracao.relatorios.title')" :subtitle="rotuloDoMes(mes)">
      <FormField v-slot="attrs" :label="t('administracao.relatorios.mes')" class="no-print w-52">
        <select v-bind="attrs" v-model="mes" @change="carregar">
          <option v-for="opcao in meses" :key="opcao" :value="opcao">{{ rotuloDoMes(opcao) }}</option>
        </select>
      </FormField>
    </PageHeader>

    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <div v-else-if="dados" class="flex flex-col gap-4">
      <Card :title="t('administracao.relatorios.membros')" icon="users">
        <p class="mb-2 text-3xl font-extrabold text-ink tabular-nums">{{ dados.membros.total }}</p>
        <dl class="divide-y divide-line text-sm">
          <div v-for="linha in dados.membros.vinculos" :key="linha.vinculo" class="flex justify-between gap-3 py-2">
            <dt class="text-muted">{{ t(`administracao.relatorios.vinculos.${linha.vinculo}`) }}</dt>
            <dd class="font-semibold tabular-nums">{{ linha.total }}</dd>
          </div>
        </dl>
      </Card>

      <Card :title="t('administracao.relatorios.eventos')" icon="calendar">
        <p v-if="!dados.eventos.length" class="text-muted">{{ t('administracao.relatorios.semEventos') }}</p>
        <ul v-else class="divide-y divide-line text-sm">
          <li v-for="evento in dados.eventos" :key="evento.id" class="flex flex-wrap justify-between gap-x-3 py-2">
            <span class="font-semibold text-ink">{{ evento.titulo }}</span>
            <span class="text-muted tabular-nums">
              {{ formatarData(evento.inicio.slice(0, 10)) }} •
              {{ t(`administracao.relatorios.estados.${evento.estado}`) }} •
              {{ t('administracao.relatorios.inscritos', { total: evento.inscritos }, evento.inscritos) }}
            </span>
          </li>
        </ul>
      </Card>

      <Card v-if="dados.contribuicoes" :title="t('administracao.relatorios.contribuicoes')" icon="money">
        <p v-if="!dados.contribuicoes.fundos.length" class="text-muted">
          {{ t('administracao.relatorios.semContribuicoes') }}
        </p>
        <dl v-else class="divide-y divide-line text-sm">
          <div v-for="linha in dados.contribuicoes.fundos" :key="linha.fundo" class="flex justify-between gap-3 py-2">
            <dt class="text-muted">{{ linha.fundo }}</dt>
            <dd class="font-semibold tabular-nums">{{ formatarCentavos(linha.total_centavos) }}</dd>
          </div>
          <div class="flex justify-between gap-3 py-2 text-base">
            <dt class="font-bold text-ink">{{ t('administracao.relatorios.total') }}</dt>
            <dd class="font-extrabold tabular-nums">{{ formatarCentavos(dados.contribuicoes.total_centavos) }}</dd>
          </div>
        </dl>
      </Card>

      <div class="no-print flex justify-end">
        <AppButton @click="exportar">{{ t('administracao.relatorios.exportar') }}</AppButton>
      </div>
    </div>
  </div>
</template>
