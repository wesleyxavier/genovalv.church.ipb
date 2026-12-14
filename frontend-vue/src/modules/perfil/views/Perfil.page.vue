<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import { formatarTelefone } from '@/modules/membros/use-cases/membros'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Tabs from '@/shared/components/organisms/Tabs.vue'
import { formatarData } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { createPerfilRepository } from '../repository/perfil.repository'
import { usePerfilViewModel } from '../viewmodels/usePerfil.viewmodel'

const { t, te } = useI18n()
const { perfil, carregando, aba, erro, carregar } = usePerfilViewModel({
  repo: createPerfilRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(carregar)

const abas = computed(() => ['dados', 'familia'].map((id) => ({ id, label: t(`perfil.${id}`) })))
const ou = (valor: string) => valor || t('perfil.naoInformado')
const dados = computed(() => {
  const p = perfil.value!
  return [
    { rotulo: t('perfil.email'), valor: ou(p.email ?? '') },
    { rotulo: t('perfil.telefone'), valor: ou(formatarTelefone(p.telefone)) },
    { rotulo: t('perfil.nascimento'), valor: ou(formatarData(p.data_nascimento ?? '')) },
  ]
})
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <PageHeader :title="t('perfil.title')" />
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <Card v-else-if="perfil">
      <div class="mb-4 flex items-center gap-4">
        <Avatar :nome="perfil.nome_completo" size="lg" />
        <div class="min-w-0">
          <p class="text-xl font-extrabold break-words text-ink">{{ perfil.nome_completo }}</p>
          <p class="text-muted">{{ t('perfil.desde', { ano: perfil.membro_desde.slice(0, 4) }) }}</p>
        </div>
      </div>

      <Tabs v-model="aba" :tabs="abas" :label="t('perfil.abas')">
        <template #dados>
          <dl class="flex flex-col divide-y divide-line">
            <div v-for="item in dados" :key="item.rotulo" class="py-3">
              <dt class="text-sm text-muted">{{ item.rotulo }}</dt>
              <dd class="font-semibold break-words text-ink">{{ item.valor }}</dd>
            </div>
          </dl>
        </template>
        <template #familia>
          <p v-if="!perfil.familia" class="text-muted">{{ t('perfil.semFamilia') }}</p>
          <template v-else>
            <p class="text-lg font-bold text-ink">{{ perfil.familia }}</p>
            <p v-if="!perfil.familiares.length" class="text-muted">{{ t('perfil.semFamiliares') }}</p>
            <ul v-else :aria-label="t('perfil.familiares')" class="mt-2 flex flex-col divide-y divide-line">
              <li v-for="(nome, indice) in perfil.familiares" :key="indice" class="flex items-center gap-3 py-2">
                <Avatar :nome="nome" />
                <span class="font-semibold text-ink">{{ nome }}</span>
              </li>
            </ul>
          </template>
        </template>
      </Tabs>

      <div class="mt-4 flex flex-wrap justify-end gap-3">
        <LinkBotao to="/perfil/senha" variant="secondary">{{ t('perfil.senha.title') }}</LinkBotao>
        <LinkBotao to="/perfil/editar">{{ t('perfil.editarAcao') }}</LinkBotao>
      </div>
    </Card>
  </div>
</template>
